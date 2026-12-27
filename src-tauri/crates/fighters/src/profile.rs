//! Who is fighting, decided once: ranks, stacks brought along and which abilities do what.

use combat::{Ability, Aim, ControlKind, DamageType, Delivery, PacketEffect};
use gamedata::kit::{Kit, Mechanic};
use gamedata::Champion;

use crate::context::{ordinary, Casts, Ctx, Who};
use crate::farmed::Farmed;
use crate::formula::worth;
use crate::stats::Body;
use crate::{counters, gear, guess, kit, ranks, Person, Sheets};

pub(crate) fn who(sheets: &Sheets, person: &Person, champion: &Champion, kit: &Kit) -> Who {
    let level = person.level.clamp(1, 20);
    let body = Body::at(champion, &kit.attack, level);
    let mut who = Who {
        level,
        minute: person.minute.max(0.0),
        ranged: kit.attack.ranged,
        uses_mana: body.uses_mana,
        uses_energy: body.energy.is_some(),
        alone: person.alone,
        adaptive_physical: body.adaptive_physical,
        ranks: [1; 5],
        ultimate_hit: None,
        counts: person.counters.clone(),
        farmed: None,
        item_haste: 0.0,
        casts: Casts::default(),
    };
    // A form that fights up close is no longer one of those who attack from afar.
    who.ranged &= kit::changed(&who, kit).is_none_or(|now| now.attack_range >= 0.0);
    brought(sheets, person, kit, &mut who);
    who.ranks = match person.ranks {
        Some([q, w, e, r]) => [1, q, w, e, r],
        None => ranks::usual(sheets, champion, kit, &who),
    };
    who.ultimate_hit = gear::ultimate_hit(&who, kit);
    who.farmed = farmed(person, kit, &who);
    who.casts = casts(&who, kit);
    spells(sheets, person, &mut who);
    who
}

/// Which ability is where and does what, with these ranks.
pub(crate) fn casts(who: &Who, kit: &Kit) -> Casts {
    let mut who = who.clone();
    who.casts = Casts::default();
    // The abilities refer to each other by position, and the rest to what they turn out to do.
    let keys = kit::keys(&Ctx::early(&who), kit);
    for key in &keys {
        who.casts.slots[key.slot as usize] |= 1 << key.index;
    }
    let made: Vec<Ability> = keys.iter().map(|key| kit::cast(&Ctx::early(&who), kit, key)).collect();
    let later: Vec<(usize, Ability)> = keys
        .iter()
        .filter(|key| key.main)
        .flat_map(|key| {
            kit::later(&Ctx::early(&who), kit, key.slot).into_iter().map(|part| (usize::from(key.index), part))
        })
        .collect();
    let ultimate = keys.iter().position(|key| key.slot == gamedata::kit::Slot::R);
    who.casts.ultimate_cooldown = ultimate.and_then(|n| made.get(n)).map_or(0.0, |ability| ability.cooldown);
    measure(&made, &later, &mut who.casts);
    if !who.uses_mana {
        // What asks for these means mana, not the energy or whatever else the keys are paid with.
        (who.casts.mana_cost, who.casts.mana_per_second) = (0.0, 0.0);
    }
    who.casts
}

/// The stacks the champion's and the runes' formulas name, informed or estimated.
fn brought(sheets: &Sheets, person: &Person, kit: &Kit, who: &mut Who) {
    let mut add = |name: &str, count: f64| {
        if who.count(name).is_none() {
            who.counts.push((name.to_string(), count));
        }
    };
    for mechanic in &kit.mechanics {
        if let Mechanic::Counter { name, max, .. } = mechanic {
            if let Some(count) = counters::estimate(name, person.minute) {
                add(name, max.map_or(count, |max| count.min(f64::from(max))));
            }
        }
    }
    for growth in person.runes.iter().filter_map(|id| sheets.rune(*id)).flat_map(|rune| &rune.growth) {
        add(&growth.name, gear::counted_units(growth, person.minute));
    }
}

/// Those of them that a key farms, unless the caller says how many there are.
fn farmed(person: &Person, kit: &Kit, who: &Who) -> Option<Farmed> {
    let mut names = kit.mechanics.iter().filter_map(|mechanic| match mechanic {
        Mechanic::Counter { name, .. } => Some(name),
        _ => None,
    });
    names.find_map(|name| {
        let said = person.counters.iter().any(|(known, _)| known == name);
        counters::farm(name, who, kit).filter(|_| !said)
    })
}

/// Which abilities damage, and with what, from the way they came out.
fn measure(made: &[Ability], later: &[(usize, Ability)], casts: &mut Casts) {
    let stats = ordinary();
    let attack = stats.base_attack_damage + stats.bonus_attack_damage;
    let mut by_kind = [0.0; 2];
    let struck = |packet: &combat::Packet| match packet.effect {
        PacketEffect::Damage(kind) if packet.aim == Aim::Enemy => Some((kind, worth(&packet.amount, &stats, &stats))),
        _ => None,
    };
    // Abilities used in a second, and the mana they cost.
    let (mut pace, mut mana) = (0.0, 0.0);
    for (n, ability) in made.iter().enumerate() {
        let itself = 1u16 << n;
        let mut lands = false;
        for (packet, (kind, amount)) in ability.packets.iter().filter_map(|packet| Some((packet, struck(packet)?))) {
            // What goes on attacks is an attack's.
            lands |= !matches!(packet.delivery, Delivery::OnAttacks { .. } | Delivery::NextAttacks { .. });
            let physical = kind == DamageType::Physical;
            let mask = if physical { &mut casts.physical } else { &mut casts.magic };
            *mask |= itself;
            by_kind[usize::from(!physical)] += amount / ability.cooldown.max(1.0);
        }
        let after = || later.iter().filter(|(of, _)| *of == n).map(|(_, part)| part);
        for (kind, amount) in after().flat_map(|part| &part.packets).filter_map(struck) {
            by_kind[usize::from(kind != DamageType::Physical)] += amount / ability.cooldown.max(1.0);
        }
        if lands {
            casts.damaging |= itself;
            casts.hits_per_second += guess::USED_AGAIN / ability.cooldown.max(0.5);
        }
        let leaves = |packet: &combat::Packet| packet.effect == PacketEffect::Retreat;
        if ability.dash > 0.0 || ability.packets.iter().any(leaves) {
            casts.dashing |= itself;
        }
        let holds = |kind| matches!(kind, ControlKind::Stun | ControlKind::Airborne | ControlKind::Root);
        if ability.controls.iter().chain(after().flat_map(|part| &part.controls)).any(|control| holds(control.kind)) {
            casts.immobilizing |= itself;
        }
        let uses = guess::USED_AGAIN / ability.cooldown.max(0.5);
        for (own, slot) in casts.paces.iter_mut().zip(casts.slots) {
            *own += if slot & itself != 0 { uses } else { 0.0 };
        }
        (pace, mana) = (pace + uses, mana + uses * ability.mana_cost);
    }
    casts.hits_per_second = casts.hits_per_second.clamp(0.1, guess::MOST_HITS_PER_SECOND);
    casts.mana_cost = mana / pace.max(0.01);
    // Nobody casts faster than that, whatever the cooldowns say.
    casts.mana_per_second = mana * (guess::MOST_HITS_PER_SECOND / pace.max(0.01)).min(1.0);
    let attacks = attack * stats.attack_speed;
    let all = attacks + by_kind[0] + by_kind[1];
    casts.damage_per_second = all;
    casts.attack_share = attacks / all.max(1.0);
    casts.magic_share = by_kind[1] / all.max(1.0);
}

/// Summoner spells come right after the champion's own abilities.
fn spells(sheets: &Sheets, person: &Person, who: &mut Who) {
    let mut n = who.casts.own().count_ones();
    for sheet in person.spells.iter().filter_map(|id| sheets.spell(*id)) {
        if gear::spell(&Ctx::early(who), sheet).is_some() {
            who.casts.spells.push((1 << n, sheet.cooldown));
            n += 1;
        }
    }
}
