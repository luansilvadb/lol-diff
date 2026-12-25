//! The public entry: checks, puts each team in a canonical order, runs and reports.

use std::cmp::Ordering;

use crate::input::Fighter;
use crate::model::{aura, compile};
use crate::outcome::{Contribution, Outcome, SimError};
use crate::scene::{self, Scene};
use crate::sim::constants::MAX_SIDE;
use crate::sim::roster::Roster;
use crate::sim::{run, MAX_CASTS};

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
    let sides = [mine, theirs];
    if sides.iter().any(|team| team.is_empty()) {
        return Err(SimError::EmptySide);
    }
    if sides.iter().any(|team| team.len() > MAX_SIDE) {
        return Err(SimError::TooManyFighters);
    }
    if sides
        .iter()
        .flat_map(|team| team.iter())
        .any(|fighter| fighter.abilities.len() > MAX_CASTS)
    {
        return Err(SimError::TooManyAbilities);
    }

    let mut roster = Roster {
        units: Vec::with_capacity(mine.len() + theirs.len()),
        split: mine.len(),
    };
    let orders = sides.map(canonical);
    for (team, order) in sides.iter().zip(&orders) {
        let mut sorted = [&team[0]; MAX_SIDE];
        for (slot, &index) in sorted.iter_mut().zip(&order[..team.len()]) {
            *slot = &team[index];
        }
        let sorted = &sorted[..team.len()];
        for (k, fighter) in sorted.iter().enumerate() {
            let granted = aura::received(sorted, k);
            roster.units.push(compile(fighter, &granted));
        }
    }

    let opening = scene::opening(scene, &roster);
    let measure = run::run(&roster, &opening, scale.clamp(0.01, 1.0));
    let (time_to_kill, time_to_die) = scene::read(scene, &measure);

    let back = |side: usize| {
        let team = roster.team(side);
        let mut done = vec![Contribution::default(); team.len()];
        for (slot, &index) in team.zip(&orders[side]) {
            done[index] = measure.done[slot];
        }
        done
    };
    Ok(Outcome {
        time_to_kill,
        time_to_die,
        margin: time_to_die - time_to_kill,
        mine: back(0),
        theirs: back(1),
    })
}

/// Indices of the team sorted by content, so float sums always add up in the same order.
fn canonical(team: &[Fighter]) -> [usize; MAX_SIDE] {
    let mut order = [0, 1, 2, 3, 4];
    order[..team.len()].sort_by(|&a, &b| team[a].partial_cmp(&team[b]).unwrap_or(Ordering::Equal));
    order
}
