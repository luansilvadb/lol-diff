//! What a cast waits for before it goes off, and how much of that there is.

use super::aim::Aim;
use super::board::Board;
use super::constants::{COVERED, MAX_SIDE};
use super::ledger::Ledger;
use super::roster::Roster;
use super::smooth::{covered, ramp, Bounds};
use super::state::State;
use super::step::Step;
use super::tags::tagged;
use crate::input::Tag;
use crate::model::amount::Live;
use crate::model::cast::{Cast, Waits};

/// How much of what `cast` waits for there is during the step, 0..=1.
pub(crate) fn met<L: Ledger>(step: &Step<L>, i: usize, cast: &Cast) -> f64 {
    let (roster, aim, gained) = (step.roster, &step.aim[i], step.view[i].range);
    let need = step.under_fire[roster.side(i)];
    let met = match cast.waits {
        Waits::Foe => match cast.needs {
            None => aim.open(cast.range + gained),
            Some(tag) => carrying(step, i, tag).1.open(cast.range + gained),
        },
        Waits::Fight => need.at_least(aim.open(roster.units[i].reach + gained)),
        Waits::Threat => need,
        // Whether the caster, or anyone on the team for an aid to allies, lacks cover.
        Waits::Wound => match cast.pick {
            Some(_) => {
                let team = roster.team(roster.side(i));
                need * team.map(|j| room(step, j, cast.aid)).fold(0.0, f64::max)
            }
            None => need * room(step, i, cast.aid),
        },
        Waits::Controlled => {
            let airborne = cast.payload.friendly().any(|p| p.cleanse == Some(true));
            held(&step.board.state[i], step.dt, airborne)
        }
    };
    match cast.pick {
        Some(allies) if allies.sure => met * company(step, i),
        _ => met,
    }
}

/// How much of anyone else of the team of `i` there is to help.
fn company<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let others = step.helped[step.roster.side(i)] - step.view[i].helped;
    others.at_least(0.0).at_most(1.0)
}

/// How much each enemy carries `tag`, and whom something that needs it on them can go to.
pub(crate) fn carrying<L: Ledger>(step: &Step<L>, i: usize, tag: Tag) -> ([f64; MAX_SIDE], Aim) {
    let aim = &step.aim[i];
    let mut on = [0.0; MAX_SIDE];
    for (k, on) in on.iter_mut().enumerate().take(aim.count) {
        *on = tagged(step.roster, step.board, step.dt, aim.first + k, tag);
    }
    (on, aim.only(on))
}

/// How much of the step is lost to control: what a cleanse would give back, with what only the air
/// holds if it lifts that too.
fn held(state: &State, dt: f64, airborne: bool) -> f64 {
    let [stun, in_the_air, others @ .., slow, _wound] = state.holds.left;
    let stun = stun - if airborne { 0.0 } else { in_the_air };
    let longest = others.into_iter().fold(stun.at_least(0.0), f64::max);
    covered(longest, dt).at_least(state.slow_share * covered(slow, dt))
}

/// 1 for someone with no unused heals or shields, 0 for someone with plenty: casting more on them
/// would only waste it and the mana. `aid` is what one use would add: the band is never narrower
/// than twice that, or each cast would overshoot the last correction and the flow would swing.
fn room<L: Ledger>(step: &Step<L>, i: usize, aid: f64) -> f64 {
    let plenty = (COVERED * step.roster.units[i].stats.health).at_least(2.0 * aid);
    1.0 - ramp(step.cover[i], 0.0, plenty)
}

/// The heals and shields someone has unused as a step of `dt` begins, or will have during it.
pub(crate) fn cover(roster: &Roster, board: &Board, i: usize, dt: f64) -> f64 {
    let state = &board.state[i];
    let there = state.mending.pool.total() + state.shields.total() + state.wards.total();
    there + coming(roster, board, i, dt)
}

/// Shields about to come up on their own at the pace health is falling, by the part of the step
/// they will be there for: someone right at the line is as covered as someone right past it.
fn coming(roster: &Roster, board: &Board, i: usize, dt: f64) -> f64 {
    let (unit, state) = (&roster.units[i], &board.state[i]);
    let falling = state.losing * dt;
    if falling <= 0.0 {
        return 0.0;
    }
    let calm = Live::default();
    let max = (unit.stats.health + state.extra) * state.up;
    let lines = board.memory[i].lifelines.iter();
    lines
        .zip(&unit.defense.lifelines)
        .filter(|(unused, _)| **unused > 0.0)
        .map(|(unused, line)| {
            let past = (line.below * max + falling - state.health) / falling;
            let shield = line.shield.on(line.shield.user(&calm), i, 1.0 - line.below);
            unused * past.clamp(0.0, 1.0) * shield * (1.0 + unit.stats.heal_shield_power)
        })
        .sum()
}
