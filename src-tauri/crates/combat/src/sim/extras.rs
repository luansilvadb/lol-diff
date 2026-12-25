//! Weapons to catch, units that fight beside the holder, echoes and attacks that wait for a key.

use super::blow::Blow;
use super::constants::{MAX_CASTS, MAX_SIDE};
use super::events::Events;
use super::ledger::Ledger;
use super::on_hit;
use super::smooth::{covered, ramp, refreshed};
use super::status::mark;
use super::step::Step;
use crate::model::offense::Extra;
use crate::outcome::Source;
use crate::rules::pace;

/// Share of the step in which units take the place of the holder's own attacks.
pub(crate) fn replaced<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let extras = &step.roster.units[i].offense.extras;
    let standing = &step.board.memory[i].extras;
    let mut replaced: f64 = 0.0;
    for (extra, &units) in extras.iter().zip(standing) {
        if let Extra::Proxy {
            replaces: true,
            ability,
            ..
        } = extra
        {
            replaced = replaced.max(if ability.is_some() {
                units.min(1.0)
            } else {
                1.0
            });
        }
    }
    replaced
}

pub(crate) fn while_ready<L: Ledger>(step: &mut Step<L>, i: usize, counts: &[f64; MAX_SIDE]) {
    let roster = step.roster;
    for extra in &roster.units[i].offense.extras {
        let Extra::WhileReady {
            source,
            ability,
            hits,
        } = extra
        else {
            continue;
        };
        let charge = step.board.memory[i]
            .casts
            .get(usize::from(*ability))
            .map_or((0.0, 0.0), |cast| (cast.charge, cast.ready));
        // In the fights it was not ready in, the next one is as far as ever.
        let ready = charge.1.max(1.0e-9);
        let on = counts.map(|count| count * ready * ramp(charge.0, 0.9 * ready, 0.1 * ready));
        let by = Source::Effect(usize::from(*source));
        step.volley(i, hits, &on, Blow::ATTACK, by);
    }
}

pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    let roster = step.roster;
    let unit = &roster.units[i];
    if unit.offense.extras.is_empty() {
        return;
    }
    let casts_used = events.used;
    let used = |ability: u8| casts_used.get(usize::from(ability)).copied().unwrap_or(0.0);
    for (e, extra) in unit.offense.extras.iter().enumerate() {
        let held = step.board.memory[i].extras[e];
        match extra {
            Extra::WhileReady { .. } => {}
            Extra::Armed {
                source,
                ability,
                held: max,
                flight,
                hits,
            } => {
                let weapons = (held + used(*ability)).min(*max);
                step.board.memory[i].extras[e] = weapons;
                // Each weapon empowers one attack per flight, and no more than there are.
                let carried = events.swings.min(weapons * step.dt / flight);
                if carried > 0.0 {
                    let on = events.attacks.map(|count| count * carried / events.swings);
                    let by = Source::Effect(usize::from(*source));
                    step.volley(i, hits, &on, Blow::ATTACK, by);
                }
            }
            Extra::Proxy {
                source,
                ability,
                max,
                seconds,
                hits,
                per_second,
                on_hit: share,
                ..
            } => {
                let cast = ability.and_then(|a| unit.casts.get(usize::from(a)));
                let units = match ability {
                    Some(a) => {
                        let grown = held + used(*a);
                        step.board.memory[i].extras[e] =
                            grown * (1.0 - (step.dt / seconds).min(1.0));
                        grown.min(*max)
                    }
                    None => *max,
                };
                let view = &step.view[i];
                let stats = &unit.stats;
                let rate = per_second.unwrap_or_else(|| {
                    pace::attack_speed(
                        stats.attack_speed,
                        stats.attack_speed_ratio,
                        view.bonus.attack_speed,
                    )
                });
                let range = cast.map_or(stats.attack_range, |c| c.range) + view.range;
                let swings = units * rate * step.dt * view.free;
                let on = step.aim[i].spread(range).map(|share| share * swings);
                let by = Source::Effect(usize::from(*source));
                step.volley(i, hits, &on, Blow::AIMED, by);
                let hits = on_hit::apply(step, i, &on, *share, Blow::AIMED);
                for (again, hits) in events.again.iter_mut().zip(hits) {
                    *again += hits;
                }
                mark(step, i, &on);
            }
            Extra::Echo {
                source,
                ability,
                copied,
                seconds,
                hits,
            } => {
                let left = refreshed(held, *seconds, used(*ability));
                let standing = covered(left, step.dt);
                step.board.memory[i].extras[e] = (left - step.dt).max(0.0);
                if standing <= 0.0 {
                    continue;
                }
                let by = Source::Effect(usize::from(*source));
                for c in (0..unit.casts.len().min(MAX_CASTS)).filter(|c| copied & (1 << c) != 0) {
                    let on = events.casts[c].map(|landed| landed * standing);
                    step.volley(i, hits, &on, Blow::AIMED, by);
                }
            }
        }
    }
}
