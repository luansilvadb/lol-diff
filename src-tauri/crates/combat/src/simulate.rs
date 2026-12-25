//! The public entry: checks, puts each team in a canonical order, runs and reports.

use std::cmp::Ordering;

use crate::input::Fighter;
use crate::model::{self, unit::Built};
use crate::outcome::{Contribution, Outcome, Part, SimError};
use crate::scene::{self, Scene};
use crate::sim::constants::{MAX_CASTS, MAX_SIDE};
use crate::sim::ledger::{Book, Ledger, NoLedger};
use crate::sim::roster::Roster;
use crate::sim::run::run;

/// The given position of each fighter of each team, by the place the simulation put it in.
type Orders = [[usize; MAX_SIDE]; 2];

/// Runs `scene`. The result does not depend on the order of either list.
pub fn simulate(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> Result<Outcome, SimError> {
    simulate_with_steps(scene, mine, theirs, 1.0)
}

/// Like `simulate`, with every time step multiplied by `scale` (clamped to 0.01..=1). Only for
/// measuring the precision of the normal grid.
pub fn simulate_with_steps(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
    scale: f64,
) -> Result<Outcome, SimError> {
    fight(scene, [mine, theirs], scale, &mut NoLedger).map(|(outcome, _)| outcome)
}

/// Like `simulate`, also telling what each ability and effect did.
pub fn simulate_explained(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
) -> Result<(Outcome, Vec<Part>), SimError> {
    let mut book = Book::default();
    let (outcome, orders) = fight(scene, [mine, theirs], 1.0, &mut book)?;
    let mut parts = Vec::new();
    for (slot, lines) in book
        .units
        .iter()
        .enumerate()
        .take(mine.len() + theirs.len())
    {
        let side = usize::from(slot >= mine.len());
        let fighter = orders[side][slot - side * mine.len()];
        for &(source, line) in lines {
            let [damage, aid, mitigated, control_seconds] = line.total;
            parts.push(Part {
                mine: side == 0,
                fighter,
                source,
                damage,
                aid,
                mitigated,
                control_seconds,
            });
        }
    }
    parts.sort_by_key(|part| (!part.mine, part.fighter, part.source));
    Ok((outcome, parts))
}

fn fight<L: Ledger>(
    scene: Scene,
    sides: [&[Fighter]; 2],
    scale: f64,
    ledger: &mut L,
) -> Result<(Outcome, Orders), SimError> {
    if sides.iter().any(|team| team.is_empty()) {
        return Err(SimError::EmptySide);
    }
    if sides.iter().any(|team| team.len() > MAX_SIDE) {
        return Err(SimError::TooManyFighters);
    }
    let mut all = sides.iter().flat_map(|team| team.iter());
    if all.any(|fighter| fighter.abilities.len() > MAX_CASTS) {
        return Err(SimError::TooManyAbilities);
    }

    let orders = sides.map(canonical);
    let mut sorted = sides.map(|team| [&team[0]; MAX_SIDE]);
    for ((team, order), sorted) in sides.iter().zip(&orders).zip(&mut sorted) {
        for (slot, &index) in sorted.iter_mut().zip(&order[..team.len()]) {
            *slot = &team[index];
        }
    }
    let Built { units, mods } =
        model::roster([&sorted[0][..sides[0].len()], &sorted[1][..sides[1].len()]]);
    let roster = Roster {
        units,
        mods,
        split: sides[0].len(),
    };

    let opening = scene::opening(scene, &roster);
    let measure = run(&roster, &opening, scale.clamp(0.01, 1.0), ledger);
    let (time_to_kill, time_to_die) = scene::read(scene, &measure);

    let back = |side: usize| {
        let team = roster.team(side);
        let mut done = vec![Contribution::default(); team.len()];
        for (slot, &index) in team.zip(&orders[side]) {
            done[index] = measure.done[slot];
        }
        done
    };
    let outcome = Outcome {
        time_to_kill,
        time_to_die,
        margin: time_to_die - time_to_kill,
        mine: back(0),
        theirs: back(1),
    };
    Ok((outcome, orders))
}

/// Indices of the team sorted by content, so float sums always add up in the same order.
fn canonical(team: &[Fighter]) -> [usize; MAX_SIDE] {
    let mut order = [0, 1, 2, 3, 4];
    order[..team.len()].sort_by(|&a, &b| team[a].partial_cmp(&team[b]).unwrap_or(Ordering::Equal));
    order
}
