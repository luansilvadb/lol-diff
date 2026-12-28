//! Casting a copy of an enemy's ultimate: of those the team facing it has, the one worth most in
//! these hands, with what reads attack damage reading ability power instead.

use std::cmp::Ordering;

use crate::input::{
    Ability, Aim, Fighter, Formula, Packet, PacketEffect, Scope, Shape, Stat, Stats, Theft,
};
use crate::sim::constants::MAX_SIDE;

/// Damage that a second of holding an enemy is worth, in choosing.
const HOLD_WORTH: f64 = 150.0;
/// Health of an ordinary target, for what grows with it, and the share of it usually gone.
const TARGET_HEALTH: f64 = 2000.0;
const WOUNDED: f64 = 0.4;

/// The teams with every `Theft::Hijack` filled in, when someone has one: what a fight is run with,
/// and so what whoever reads its parts back has to read them off.
pub fn taken(sides: [&[Fighter]; 2]) -> Option<[Vec<Fighter>; 2]> {
    let hijacks = |fighter: &Fighter| {
        fighter
            .abilities
            .iter()
            .any(|a| matches!(a.theft, Theft::Hijack { .. }))
    };
    if !sides.iter().any(|team| team.iter().any(hijacks)) {
        return None;
    }
    Some([0, 1].map(|side| {
        sides[side]
            .iter()
            .map(|fighter| filled(fighter, sides[1 - side]))
            .collect()
    }))
}

fn filled(fighter: &Fighter, enemies: &[Fighter]) -> Fighter {
    let mut out = fighter.clone();
    for own in &mut out.abilities {
        let Theft::Hijack {
            per_attack_damage,
            per_bonus_attack_damage,
        } = own.theft
        else {
            continue;
        };
        let ratios = (per_attack_damage, per_bonus_attack_damage);
        let offered = enemies.iter().flat_map(|enemy| &enemy.abilities);
        let offered = offered.filter(|a| a.theft == Theft::Takeable && a.needs.is_none());
        let weighed = offered
            .map(|a| converted(a, ratios))
            .map(|a| (worth(&a, &fighter.stats, fighter.level), a));
        let best = weighed.max_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal))
        });
        if let Some((_, stolen)) = best {
            // It waits and costs as the key that takes it: the copy itself is cast freely.
            let mut copy = Ability {
                cooldown: own.cooldown,
                mana_cost: own.mana_cost,
                mana_first: own.mana_first,
                growth: own.growth,
                theft: Theft::None,
                waits_with: None,
                ..stolen
            };
            copy.packets.retain(|packet| !paid_in_health(packet));
            *own = copy;
        }
    }
    out
}

fn paid_in_health(packet: &Packet) -> bool {
    packet.aim == Aim::Caster && matches!(packet.effect, PacketEffect::Damage(_))
}

/// `ability` in the thief's hands: unless it already grows with ability power, what grew with
/// attack damage grows with that instead, so much for each point of total or bonus damage.
fn converted(ability: &Ability, (total, bonus): (f64, f64)) -> Ability {
    let mut out = ability.clone();
    let again = out.recast.iter_mut().flat_map(|recast| &mut recast.packets);
    let mut amounts: Vec<&mut Formula> = out
        .packets
        .iter_mut()
        .chain(again)
        .map(|p| &mut p.amount)
        .collect();
    let grows = |amount: &&mut Formula| {
        amount
            .terms
            .iter()
            .any(|term| term.stat == Stat::AbilityPower)
    };
    if amounts.iter().any(grows) {
        return out;
    }
    for term in amounts.iter_mut().flat_map(|amount| &mut amount.terms) {
        if term.stat == Stat::AttackDamage && !term.target {
            term.coef *= if term.scope == Scope::Bonus {
                bonus
            } else {
                total
            };
            (term.stat, term.scope) = (Stat::AbilityPower, Scope::Total);
        }
    }
    out
}

/// About how much a cast of it does: what it deals or gives, and the time it holds.
fn worth(ability: &Ability, stats: &Stats, level: u8) -> f64 {
    let size = |amount: &Formula| value(amount, stats, level).max(0.0);
    let counts = |effect: PacketEffect| {
        matches!(
            effect,
            PacketEffect::Damage(_) | PacketEffect::Heal | PacketEffect::Shield { .. }
        )
    };
    let dealt: f64 = ability
        .packets
        .iter()
        .filter(|p| counts(p.effect))
        .map(|p| size(&p.amount))
        .sum();
    let again = ability.recast.as_ref().map_or(0.0, |recast| {
        let each: f64 = recast
            .packets
            .iter()
            .filter(|p| counts(p.effect))
            .map(|p| size(&p.amount))
            .sum();
        each * f64::from(recast.times)
    });
    let shots = ability.channel.map_or(1.0, |channel| {
        (channel.seconds * channel.per_second).max(1.0)
    });
    let reached = match ability.shape {
        Shape::Single => 1.0,
        Shape::Area { targets } => targets.max(1.0),
        Shape::Everyone => MAX_SIDE as f64,
        Shape::Beside { targets } => targets.max(1.0),
    };
    let held: f64 = ability.controls.iter().map(|control| control.seconds).sum();
    (dealt * shots + again) * reached + held * reached * HOLD_WORTH
}

fn value(amount: &Formula, stats: &Stats, level: u8) -> f64 {
    let flat = amount.flat + amount.per_level * f64::from(level.saturating_sub(1));
    let of = |stat, scope, target| read(stats, stat, scope, target);
    let terms = amount.terms.iter().map(|term| {
        let times = term
            .times
            .map_or(1.0, |(stat, scope, target)| of(stat, scope, target));
        term.coef * of(term.stat, term.scope, term.target) * times
    });
    let sum = flat + terms.sum::<f64>();
    sum.max(amount.floor.unwrap_or(sum))
        .min(amount.ceiling.unwrap_or(f64::INFINITY))
}

fn read(stats: &Stats, stat: Stat, scope: Scope, target: bool) -> f64 {
    let split = |total: f64, base: f64| match scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => (total - base).max(0.0),
    };
    let health = if target { TARGET_HEALTH } else { stats.health };
    match stat {
        Stat::AbilityPower => split(stats.ability_power, 0.0),
        Stat::AttackDamage => split(
            stats.base_attack_damage + stats.bonus_attack_damage,
            stats.base_attack_damage,
        ),
        Stat::Armor => split(stats.armor, stats.base_armor),
        Stat::MagicResist => split(stats.magic_resist, stats.base_magic_resist),
        Stat::Health => split(health, stats.base_health),
        Stat::CurrentHealth => health * (1.0 - WOUNDED),
        Stat::MissingHealth => health * WOUNDED,
        Stat::CurrentHealthFraction => 1.0 - WOUNDED,
        Stat::MissingHealthFraction => WOUNDED,
        Stat::Mana => split(stats.mana, stats.base_mana),
        _ => 0.0,
    }
}
