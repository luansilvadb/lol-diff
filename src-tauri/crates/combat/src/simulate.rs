//! The public entry: checks, puts each team in a canonical order, runs and reports.

use std::cmp::Ordering;

use crate::input::{Effect, Fighter};
use crate::model;
use crate::outcome::{Contribution, Outcome, SimError};
use crate::scene::{self, Scene};
use crate::sim::chance::sharpness;
use crate::sim::constants::{MAX_CASTS, MAX_SIDE, MAX_TRIGGERED};
use crate::sim::ledger::{Ledger, NoLedger};
use crate::sim::roster::Roster;
use crate::sim::run::run;
use crate::tuning::Tuning;

/// The shares of health each side starts with in the fights `simulate_steady` adds to the one as
/// given: a little short on one side, then on the other.
const NEARBY: [[f64; 2]; 2] = [[0.94, 1.0], [1.0, 0.94]];

/// The given position of each fighter of each team, by the place the simulation put it in.
pub(crate) type Orders = [[usize; MAX_SIDE]; 2];

/// Runs `scene`. The result does not depend on the order of either list.
pub fn simulate(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> Result<Outcome, SimError> {
    simulate_tuned(scene, mine, theirs, &Tuning::default())
}

/// Like `simulate`, with other values for the numbers that are the model's own choice.
pub fn simulate_tuned(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
    tuning: &Tuning,
) -> Result<Outcome, SimError> {
    let how = How {
        tuning: *tuning,
        ..How::default()
    };
    fight(scene, [mine, theirs], &how, &mut NoLedger).map(|(outcome, _)| outcome)
}

/// Like `simulate`, with every time step multiplied by `scale` (clamped to 0.01..=1). Only for
/// measuring the precision of the normal grid.
pub fn simulate_with_steps(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
    scale: f64,
) -> Result<Outcome, SimError> {
    let how = How {
        scale,
        ..How::default()
    };
    fight(scene, [mine, theirs], &how, &mut NoLedger).map(|(outcome, _)| outcome)
}

/// Like `simulate`, with the figures averaged over the fight as given and two where one side starts
/// a little short of health. A near-even fight, won by whoever falls an instant earlier, then moves
/// with a small change instead of jumping. Costs about three times as much; the contributions are
/// those of the fight as given.
pub fn simulate_steady(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
) -> Result<Outcome, SimError> {
    let how = How {
        nearby: &NEARBY,
        ..How::default()
    };
    fight(scene, [mine, theirs], &how, &mut NoLedger).map(|(outcome, _)| outcome)
}

/// How a fight is run, apart from who is in it.
pub(crate) struct How<'a> {
    /// Multiplies every time step.
    scale: f64,
    /// Shares of health of the fights averaged with the one as given.
    nearby: &'a [[f64; 2]],
    tuning: Tuning,
}

impl Default for How<'_> {
    fn default() -> Self {
        Self {
            scale: 1.0,
            nearby: &[],
            tuning: Tuning::default(),
        }
    }
}

pub(crate) fn fight<L: Ledger>(
    scene: Scene,
    sides: [&[Fighter]; 2],
    how: &How,
    ledger: &mut L,
) -> Result<(Outcome, Orders), SimError> {
    if sides.iter().any(|team| team.is_empty()) {
        return Err(SimError::EmptySide);
    }
    if sides.iter().any(|team| team.len() > MAX_SIDE) {
        return Err(SimError::TooManyFighters);
    }
    let mut all = sides.iter().flat_map(|team| team.iter());
    let triggered = |fighter: &Fighter| {
        let effects = fighter.effects.iter();
        effects
            .filter(|e| matches!(e, Effect::Triggered { .. }))
            .count()
    };
    if all.any(|f| f.abilities.len() > MAX_CASTS || triggered(f) > MAX_TRIGGERED) {
        return Err(SimError::TooManyAbilities);
    }

    let taken = model::hijack::taken(sides);
    let sides = taken
        .as_ref()
        .map_or(sides, |[mine, theirs]| [mine.as_slice(), theirs.as_slice()]);

    let orders = sides.map(canonical);
    let mut sorted = sides.map(|team| [&team[0]; MAX_SIDE]);
    for ((team, order), sorted) in sides.iter().zip(&orders).zip(&mut sorted) {
        for (slot, &index) in sorted.iter_mut().zip(&order[..team.len()]) {
            *slot = &team[index];
        }
    }
    let tuning = how.tuning.sane();
    let rhythm = scene::rhythm(scene, &tuning);
    let teams = [&sorted[0][..sides[0].len()], &sorted[1][..sides[1].len()]];
    let stretch = scene::stretch(sides[0].len() + sides[1].len());
    let built = model::roster(teams, &rhythm, stretch);
    let mut roster = Roster {
        units: built.units,
        mods: built.mods,
        pools: built.pools,
        tags: built.tags,
        guarded: built.guarded,
        shares_hits: built.shares_hits,
        veiled: built.veiled,
        secludes: built.secludes,
        split: sides[0].len(),
        tuning,
        stretch,
        // Whoever is out of it for the moment is not in the area either.
        crowd: tuning.bunched / stretch,
        close_call: scene::close_call(scene, &tuning),
        sharp: teams.map(|team| sharpness(team.len())),
    };

    let opening = scene::opening(scene, &roster, rhythm);
    let scale = if how.scale.is_nan() {
        1.0
    } else {
        how.scale.clamp(0.01, 1.0)
    };
    let measure = run(&roster, &opening, scale, ledger);
    let mut reading = scene::read(&roster, &measure);
    let given: [f64; 2 * MAX_SIDE] =
        std::array::from_fn(|i| roster.units.get(i).map_or(0.0, |unit| unit.start_health));
    for shares in how.nearby {
        for (i, unit) in roster.units.iter_mut().enumerate() {
            unit.start_health = given[i] * shares[usize::from(i >= roster.split)];
        }
        let other = run(&roster, &opening, scale, &mut NoLedger);
        let other = scene::read(&roster, &other);
        reading.margin += other.margin;
        reading.time_to_kill += other.time_to_kill;
        reading.time_to_die += other.time_to_die;
    }
    let fights = 1.0 + how.nearby.len() as f64;

    let back = |side: usize| {
        let team = roster.team(side);
        let mut done = vec![Contribution::default(); team.len()];
        for (slot, &index) in team.zip(&orders[side]) {
            done[index] = measure.done[slot];
        }
        done
    };
    let outcome = Outcome {
        time_to_kill: reading.time_to_kill / fights,
        time_to_die: reading.time_to_die / fights,
        margin: reading.margin / fights,
        mine: back(0),
        theirs: back(1),
    };
    if outcome.in_numbers() {
        Ok((outcome, orders))
    } else {
        Err(SimError::NotANumber)
    }
}

/// Indices of the team sorted by content, so float sums always add up in the same order.
fn canonical(team: &[Fighter]) -> [usize; MAX_SIDE] {
    let mut order = [0, 1, 2, 3, 4];
    order[..team.len()].sort_by(|&a, &b| team[a].partial_cmp(&team[b]).unwrap_or(Ordering::Equal));
    order
}
