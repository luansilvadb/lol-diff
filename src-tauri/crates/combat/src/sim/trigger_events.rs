//! How much of a triggered effect's event the step held, and on which enemies when it says.

use super::coef::{seen, Seen};
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::events::Events;
use super::landed;
use super::ledger::Ledger;
use super::nth::{self, Needed};
use super::smooth::{covered, ramp};
use super::step::Step;
use crate::input::{Against, Condition, Event, Hitters};
use crate::model::cast::{Cast, Trigger};
use crate::model::slots::named;

/// Damage worth this share of health a second counts as being hurt.
const HURT: f64 = 0.01;
/// In how many parts the damage something waits for is counted: it goes off over the last of them.
const PARTS: f64 = 4.0;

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
    let landing = |on: [f64; MAX_SIDE]| (on.iter().sum(), Some(on));
    match trigger.event {
        // What is left of its single time: it waits until it can land.
        Event::Start => ((1.0 - step.board.memory[i].casts[c].gauge).max(0.0), None),
        Event::Every => lasting(1.0),
        Event::Counted(counted) => landing(events.setting_off(counted)),
        Event::Landed(counted) => landing(events.landed_once(counted)),
        Event::Cast(mask) => {
            let cast = |(c, used): (usize, &f64)| {
                if named(mask, c) {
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
        Event::Controlled => lasting(covered(state.stunned(), dt)),
        Event::Support => happens(step.supported[i]),
        // During the last step: whoever gives them may not have acted yet in this one.
        Event::Shielded => (state.felt.shielded, None),
        Event::Takedown => (step.board.fallen[1 - roster.side(i)], None),
        Event::HealthBelow(line) => {
            let health = step.heading.unwrap_or(state.health);
            let share = state.standing_share(health, unit.stats.health + state.extra);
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
        Event::HurtBy { damage, within } => {
            // Taken during the last step.
            let mut parts = [0.0; MAX_SIDE];
            parts[0] = PARTS * state.felt.damage * dt / damage.max(1.0);
            let needed = Needed {
                every: PARTS,
                within,
                rest: 0.0,
            };
            (nth::count(step, (i, c), needed, parts)[0], None)
        }
        Event::HealthDealt { share, within } => {
            let mut parts = [0.0; MAX_SIDE];
            for (part, j) in parts.iter_mut().zip(roster.foes(i)) {
                let worth = share.max(0.01) * roster.units[j].stats.health;
                *part = PARTS * step.inbox[j].damage[roster.local(i)] / worth;
            }
            let needed = Needed {
                every: PARTS,
                within,
                rest: 0.0,
            };
            landing(nth::count(step, (i, c), needed, parts))
        }
        Event::Nth {
            counted,
            by,
            every,
            within,
            rest,
        } => {
            let mut hits = events.setting_off(counted);
            if by != Hitters::Holder {
                let asked = (counted.attacks, counted.abilities != 0);
                let more = landed::by_allies(step, i, by, asked);
                hits.iter_mut()
                    .zip(more)
                    .for_each(|(hit, more)| *hit += more);
            }
            on_target(step, i, (trigger, None), &mut hits);
            let needed = Needed {
                every: f64::from(every.max(1)),
                within,
                rest,
            };
            landing(nth::count(step, (i, c), needed, hits))
        }
    }
}

/// A condition about the target is asked of each enemy by itself, since one use can work on some of
/// those it reaches and not on the others.
pub(crate) fn on_target<L: Ledger>(
    step: &Step<L>,
    i: usize,
    (trigger, bearing): (&Trigger, Option<[f64; MAX_SIDE]>),
    on: &mut [f64; MAX_SIDE],
) {
    let aim = &step.aim[i];
    let when = trigger.when.iter().filter(|when| of_target(**when));
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        if *hit <= 0.0 {
            continue;
        }
        for when in when.clone() {
            *hit *= match (when, bearing) {
                (Condition::Tagged { .. }, Some(bearing)) => bearing[k],
                _ => super::coef::holds(*when, &seen_by(step, i, aim.first + k, k)),
            };
        }
    }
}

pub(crate) fn seen_by<'s, L: Ledger>(step: &'s Step<L>, i: usize, j: usize, k: usize) -> Seen<'s> {
    let views: &[_; MAX_UNITS] = step.view;
    let distance = step.aim[i].distance[k];
    seen(step.roster, step.board, views, (i, j), distance, step.dt)
}

/// Whether a condition reads whom something lands on.
pub(crate) fn of_target(when: Condition) -> bool {
    matches!(
        when,
        Condition::TargetBelow(_)
            | Condition::TargetAbove(_)
            | Condition::FartherThan(_)
            | Condition::CloserThan(_)
            | Condition::TargetImpaired
            | Condition::TargetAlone(_)
            | Condition::Tagged { .. }
    )
}
