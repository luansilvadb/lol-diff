//! Hits as someone other than who made them sees them.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::events::Events;
use super::ledger::Ledger;
use super::step::Step;
use crate::input::Hitters;

/// What one fighter landed on each enemy during a step.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Landed {
    pub attacks: [f64; MAX_SIDE],
    pub abilities: [f64; MAX_SIDE],
}

pub(crate) type AllLanded = [Landed; MAX_UNITS];

impl Landed {
    pub fn of(events: &Events) -> Self {
        Self {
            attacks: events.attacks,
            abilities: events.hits,
        }
    }
}

/// What the allies of `i` that `by` counts landed on each enemy. Of the last step: in this one some
/// of them have yet to act, and who comes first must not matter.
pub(crate) fn by_allies<L: Ledger>(
    step: &Step<L>,
    i: usize,
    by: Hitters,
    (attacks, abilities): (bool, bool),
) -> [f64; MAX_SIDE] {
    let mut hits = [0.0; MAX_SIDE];
    let roster = step.roster;
    for j in roster.team(roster.side(i)).filter(|&j| j != i) {
        let part = match by {
            Hitters::Holder => 0.0,
            Hitters::Team => 1.0,
            Hitters::MeleeTeam => roster.units[j].front,
        };
        let landed = &step.board.landed[j];
        for (k, hit) in hits.iter_mut().enumerate() {
            if attacks {
                *hit += part * landed.attacks[k];
            }
            if abilities {
                *hit += part * landed.abilities[k];
            }
        }
    }
    hits
}
