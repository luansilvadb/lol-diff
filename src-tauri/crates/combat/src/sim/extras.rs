//! Weapons to catch, units that fight beside the holder, echoes and attacks that wait for a key.

use super::blow::Blow;
use super::constants::{MAX_CASTS, MAX_SIDE};
use super::events::Events;
use super::ledger::Ledger;
use super::on_hit;
use super::smooth::{covered, outlasting, refreshed};
use super::status::mark;
use super::step::Step;
use crate::model::offense::Extra;
use crate::model::slots::named;
use crate::outcome::Source;
use crate::rules::pace;

/// Share of the step in which units take the place of the holder's own attacks.
pub(crate) fn replaced<L: Ledger>(step: &Step<L>, i: usize, events: &Events) -> f64 {
    let extras = &step.roster.units[i].offense.extras;
    let standing = &step.board.memory[i].extras;
    let mut replaced: f64 = 0.0;
    for (extra, &held) in extras.iter().zip(standing) {
        if let Extra::Proxy {
            replaces: true,
            ability,
            seconds,
            ..
        } = extra
        {
            let units = |a: u8| stood(held, used(events, a), *seconds, step.dt).0;
            replaced = replaced.max(ability.map_or(1.0, units).min(1.0));
        }
    }
    replaced
}

/// Uses of a key during the step.
fn used(events: &Events, ability: u8) -> f64 {
    let used = events.used.get(usize::from(ability));
    used.copied().unwrap_or(0.0)
}

/// How many units stood on average over the step, `held` of them from before and `new` ones coming
/// during it, and how many are left.
fn stood(held: f64, new: f64, seconds: f64, dt: f64) -> (f64, f64) {
    let (kept, fresh) = outlasting(seconds, dt);
    let left = held * kept + new * fresh;
    ((held + new - left) * seconds / dt, left)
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
        // What is at hand of a single use is in how many of the fights it is ready.
        let ready = step.board.memory[i]
            .casts
            .get(usize::from(*ability))
            .map_or(0.0, |cast| cast.refill.at_hand().min(1.0));
        let on = counts.map(|count| count * ready);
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
                let weapons = (held + used(events, *ability)).min(*max);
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
                        let (units, left) = stood(held, used(events, *a), *seconds, step.dt);
                        step.board.memory[i].extras[e] = left;
                        units.min(*max)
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
            Extra::Quiet { by, seconds, .. } => {
                let left = refreshed(held, *seconds, used(events, *by), step.dt);
                step.board.memory[i].extras[e] = (left - step.dt).max(0.0);
            }
            Extra::Echo {
                source,
                ability,
                copied,
                seconds,
                hits,
            } => {
                let left = refreshed(held, *seconds, used(events, *ability), step.dt);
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

/// Share of the step in which cast `c` of `i` controls nobody.
pub(crate) fn quieted<L: Ledger>(step: &Step<L>, i: usize, c: usize) -> f64 {
    let extras = step.roster.units[i].offense.extras.iter();
    let mine = extras.zip(&step.board.memory[i].extras).filter_map(|(extra, &left)| match extra {
        Extra::Quiet { quieted, .. } if named(*quieted, c) => Some(covered(left, step.dt)),
        _ => None,
    });
    mine.fold(0.0, f64::max)
}
