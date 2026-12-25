//! How far each fighter is from being dead, in shares of its health bar.

use super::board::Board;
use super::constants::MAX_UNITS;
use super::roster::Roster;

use crate::input::StateKind;
use crate::model::amount::Live;

/// Where a fighter stands at the end of a step.
#[derive(Clone, Copy, Default)]
pub(crate) struct Standing {
    /// Share of its bar it has or is sure to get back.
    pub share: f64,
    /// Chance of being dead by now if the fight went on from here in many ways.
    pub dead: f64,
    /// Seconds by which something that keeps it from dying puts that death off.
    pub delay: f64,
}

impl Standing {
    /// `part` of the way from here to `later`.
    pub fn towards(self, later: Standing, part: f64) -> Standing {
        let share = self.share + (later.share - self.share) * part;
        Standing {
            share,
            dead: dead(share),
            delay: later.delay,
        }
    }
}

/// `health` is each fighter's health.
pub(crate) fn standing(
    roster: &Roster,
    board: &Board,
    health: &[f64; MAX_UNITS],
) -> [Standing; MAX_UNITS] {
    let mut all = [Standing::default(); MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        let (state, memory) = (&board.state[i], &board.memory[i]);
        let max = unit.stats.health + state.extra;
        // A heal or a second life still to come counts from the start: the moment it is handed
        // out must not be a jump, and losing what it will give back costs nothing.
        let mut left = health[i];
        for (unused, line) in memory.lifelines.iter().zip(&unit.defense.lifelines) {
            if *unused > 0.0 {
                let power = 1.0 + unit.stats.heal_shield_power;
                let heal = line.heal.user(&Live::default());
                left += unused * line.heal.on(heal, i, 1.0 - line.below) * power;
            }
        }
        if let Some((_, share, _)) = unit.defense.revive {
            left += memory.revive * share * max;
        }
        let share = (left / max).clamp(0.0, 1.0);
        let spared = memory.undying * unit.defense.undying;
        all[i] = Standing {
            share,
            dead: dead(share),
            delay: state.kinds[StateKind::Undying as usize].max(spared),
        };
    }
    all
}

/// Chance of someone brought down to this share of its bar ending up dead. The simulation is an
/// average: whoever it leaves with a sliver fell in many of the fights it stands for.
fn dead(share: f64) -> f64 {
    let missing = 1.0 - share;
    (missing * missing) * (missing * missing)
}
