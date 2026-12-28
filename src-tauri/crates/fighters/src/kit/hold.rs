//! Whether holding a key to its most is worth more than what the champion would do in that time:
//! attack, with what its attacks carry, use the other keys as they come back and use this one again
//! sooner. What holding it sets off harder on its target counts for it, and so does each second more
//! it stops whom it hits, worth a second of what its champion does.

use combat::{Ability, Aim, ControlKind, Counted, Delivery, Effect, Event, PacketEffect, Shape, Stats, Strike};
use gamedata::kit::Kit;

use super::keys::Key;
use super::{cast, charge};
use crate::context::{self, Ctx};
use crate::formula::{scaled, worth};
use crate::guess;
use crate::late::Late;

pub(crate) struct Hold<'a> {
    /// Where the key stands among the champion's abilities.
    place: usize,
    full: Late<'a, Option<Ability>>,
    amplifies: f64,
}

impl<'a> Hold<'a> {
    pub(super) fn new(ctx: &Ctx, kit: &'a Kit, place: usize, key: Key<'a>) -> Option<Self> {
        let (sheet, rank) = (key.sheet, key.rank);
        let amplifies = sheet.charge.and_then(|charge| charge.amplifies).unwrap_or(0.0);
        charge::grows_damage(ctx, sheet, rank).then(|| {
            let full = Late::new(ctx, move |ctx| {
                charge::full(ctx, sheet, rank).map(|full| cast::charged(ctx, kit, &key, Some(full)))
            });
            Self { place, full, amplifies }
        })
    }
}

/// Puts the held key in the place of the one let go at once, where that is worth it. The first `keys`
/// of `abilities` are the champion's own, and the first `own` of `effects` come from its sheet.
pub(crate) fn settle(
    ctx: &Ctx,
    holds: &[Hold],
    abilities: &mut [Ability],
    keys: usize,
    effects: &mut [Effect],
    own: usize,
) {
    for hold in holds {
        let Some(full) = hold.full.get(ctx) else { continue };
        let Some(tap) = abilities.get(hold.place) else { continue };
        let sheet = &ctx.stats();
        let foe = context::ordinary();
        let reached = |ability: &Ability| match ability.shape {
            Shape::Area { targets } if !ctx.who.alone => targets,
            _ => 1.0,
        };
        let often = |ability: &Ability| (1.0 + sheet.ability_haste / 100.0) / ability.cooldown.max(1.0);
        let dealt = |ability: &Ability| damage(ability, sheet, &foe) * reached(ability);
        let others = abilities.iter().take(keys).enumerate().filter(|(n, _)| *n != hold.place);
        let meanwhile = attacks(effects, sheet, &foe)
            + others.map(|(_, ability)| dealt(ability) * often(ability)).sum::<f64>()
            + dealt(tap) * often(tap);
        let more = set_off(&effects[..own.min(effects.len())], abilities, hold.place, sheet, &foe);
        let gain = dealt(&full) - dealt(tap) + hold.amplifies * more;
        let longer = (stopped(&full) - stopped(tap)) * reached(&full);
        if gain + longer * meanwhile <= (full.cast_time - tap.cast_time) * meanwhile {
            continue;
        }
        let own = own.min(effects.len());
        amplify(&mut effects[..own], hold.place, 1.0 + hold.amplifies);
        if let Some(tap) = abilities.get_mut(hold.place) {
            *tap = full;
        }
    }
}

/// What one use deals to whom it is aimed at, before resistances.
fn damage(ability: &Ability, own: &Stats, foe: &Stats) -> f64 {
    let dealt = |packet: &combat::Packet| {
        let hurts = matches!(packet.effect, PacketEffect::Damage(_)) && packet.aim == Aim::Enemy;
        let times = match packet.delivery {
            Delivery::NextAttacks { attacks } => attacks,
            _ => 1.0,
        };
        if hurts {
            worth(&packet.amount, own, foe).max(0.0) * times
        } else {
            0.0
        }
    };
    let again = ability
        .recast
        .as_ref()
        .map_or(0.0, |recast| f64::from(recast.times) * recast.packets.iter().map(dealt).sum::<f64>());
    ability.packets.iter().map(dealt).sum::<f64>() + again
}

/// Seconds one use keeps whom it hits from moving.
fn stopped(ability: &Ability) -> f64 {
    let still = [ControlKind::Stun, ControlKind::Root, ControlKind::Airborne];
    ability.controls.iter().filter(|control| still.contains(&control.kind)).map(|control| control.seconds).sum()
}

fn struck(hits: &[Strike], own: &Stats, foe: &Stats) -> f64 {
    hits.iter().map(|hit| worth(&hit.damage, own, foe).max(0.0)).sum()
}

/// Damage a second of its attacks, with what they carry.
fn attacks(effects: &[Effect], own: &Stats, foe: &Stats) -> f64 {
    let crits = 1.0 + own.crit_chance * (own.crit_damage - 1.0);
    let blow = (own.base_attack_damage + own.bonus_attack_damage) * crits;
    let carried = effects.iter().map(|effect| match effect {
        Effect::OnHit(hit) => worth(&hit.damage, own, foe).max(0.0) * if hit.crit { crits } else { 1.0 },
        Effect::EveryNth { counted, every, hits, .. } if counted.attacks => {
            struck(hits, own, foe) / f64::from((*every).max(1))
        }
        Effect::Triggered { on: Event::Counted(counted), does, .. } if counted.attacks => {
            damage(does, own, foe) / (does.cooldown * own.attack_speed).max(1.0)
        }
        _ => 0.0,
    });
    own.attack_speed * (blow + carried.sum::<f64>())
}

/// Damage that one use of the key at `place` sets off on its target: the stacks it releases and the
/// marks only it spends, each as often as it is there to be set off.
fn set_off(effects: &[Effect], abilities: &[Ability], place: usize, own: &Stats, foe: &Stats) -> f64 {
    let this = Counted::ability(place);
    let wait = |n: usize| abilities.get(n).map_or(1.0, |ability| ability.cooldown.max(1.0));
    let each = |effect: &Effect| match effect {
        Effect::Stored { release: Some(by), max, first, each, .. } if usize::from(*by) == place => {
            let stacks = (f64::from(*max) * guess::STACKS_HELD).max(1.0);
            struck(first, own, foe) + struck(each, own, foe) * (stacks - 1.0)
        }
        Effect::Mark { applied, spent, hits, .. } if *spent == this => {
            // A mask names no more abilities than it has bits.
            let named = abilities.len().min(u16::BITS as usize);
            let marks = (0..named).filter(|n| applied.abilities & (1 << n) != 0);
            let rate: f64 = marks.map(|n| 1.0 / wait(n)).sum();
            struck(hits, own, foe) * (rate * wait(place)).min(1.0)
        }
        _ => 0.0,
    };
    effects.iter().map(each).sum()
}

/// Makes what only the key at `place` sets off `times` as big.
fn amplify(effects: &mut [Effect], place: usize, times: f64) {
    let this = Counted::ability(place);
    for effect in effects {
        let grown: Vec<&mut Strike> = match effect {
            Effect::Stored { release: Some(by), first, each, .. } if usize::from(*by) == place => {
                first.iter_mut().chain(each.iter_mut()).collect()
            }
            Effect::Mark { spent, hits, .. } if *spent == this => hits.iter_mut().collect(),
            _ => continue,
        };
        for hit in grown {
            hit.damage = scaled(std::mem::take(&mut hit.damage), times);
        }
    }
}
