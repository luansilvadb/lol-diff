//! How much of a triggered effect's event the step held, and on which enemies when it says.

use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::release::dealt_by;
use super::smooth::{covered, ramp};
use super::step::Step;
use crate::input::{Against, Event};
use crate::model::cast::{Cast, Trigger};

/// Damage worth this share of health a second counts as being hurt.
const HURT: f64 = 0.01;

/// How many times the event happened this step, and on which enemies when it says.
pub(crate) fn happened<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    (cast, trigger): (&Cast, &Trigger),
    events: &Events,
) -> (f64, Option<[f64; MAX_SIDE]>) {
    let dt = step.dt;
    let roster = step.roster;
    let unit = &roster.units[i];
    let state = &step.board.state[i];
    // A state rather than an event: with no cooldown it counts by the second.
    let lasting = |presence: f64| {
        let times = if trigger.uncapped { dt } else { 1.0 };
        (presence.min(1.0) * times, None)
    };
    let happens = |times: f64| (times.min(1.0), None);
    match trigger.event {
        // What is left of its single time: it waits until it can land.
        Event::Start => ((1.0 - step.board.memory[i].casts[c].gauge).max(0.0), None),
        Event::Every => lasting(1.0),
        Event::Counted(counted) => {
            let landed = events.setting_off(counted);
            (landed.iter().sum(), Some(landed))
        }
        Event::Cast(mask) => {
            let cast = |(c, used): (usize, &f64)| {
                let named = c < 16 && mask & (1 << c) != 0;
                if named {
                    *used
                } else {
                    0.0
                }
            };
            (events.used.iter().enumerate().map(cast).sum(), None)
        }
        Event::Hurt(of) => {
            let felt = state.felt;
            let taken = match of {
                Against::Attacks | Against::Criticals => felt.attacks,
                Against::Magic | Against::MagicAndTrue => felt.magic,
                Against::Physical => felt.damage - felt.magic,
                Against::All | Against::Abilities => felt.damage,
            };
            lasting(ramp(taken, 0.0, HURT * unit.stats.health))
        }
        Event::Impair => happens(step.impaired[i]),
        Event::Immobilize => happens(step.immobilized[i]),
        Event::Controlled => lasting(covered(state.stun, dt)),
        Event::Support => happens(step.supported[i]),
        Event::Shielded => lasting(ramp(state.felt.shield, 0.0, 1.0)),
        Event::Takedown => (step.board.fallen[1 - roster.side(i)], None),
        Event::HealthBelow(line) => {
            let share = state.standing_share(unit.stats.health + state.extra);
            lasting(ramp(line + 0.025 - share, 0.0, 0.05))
        }
        Event::Energized {
            per_attack,
            per_second,
        } => {
            let gained =
                per_attack.max(0.0) * events.swings + per_second.max(0.0) * dt * roster.stretch;
            let gauge = &mut step.board.memory[i].casts[c].gauge;
            *gauge = (*gauge + gained).min(100.0 * cast.stored.max(1.0));
            let full = (*gauge / 100.0).min(events.swings);
            (full.max(0.0), Some(events.attacks))
        }
        Event::HealthDealt { share } => {
            let foes = roster.foes(i);
            let health: f64 = foes.clone().map(|j| roster.units[j].stats.health).sum();
            let worth = share.max(0.01) * health / foes.len() as f64;
            happens(dealt_by(step, i) / worth)
        }
    }
}
