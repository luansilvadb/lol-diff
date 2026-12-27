//! The order in which stats that feed on each other are worked out.

use combat::Stats;
use gamedata::gear::GearStat as G;
use gamedata::kit::Scope;

use super::assemble::assemble;
use super::rule::value;
use super::{Bag, Body, CritRule, How, Pace, Rule};
use crate::context::{Final, Who};

/// Attack damage one point of adaptive force is worth; it is one point of ability power.
pub(crate) const ADAPTIVE_ATTACK_DAMAGE: f64 = 0.6;

/// Each stat is complete before anything reads it: mana feeds health (Awe), health feeds attack
/// damage and ability power, and what multiplies a stat comes after all that adds to it.
const ORDER: [G; 12] = [
    G::Mana,
    G::MoveSpeedPercent,
    G::MoveSpeed,
    G::Health,
    G::Armor,
    G::MagicResist,
    G::AttackSpeed,
    G::CritChance,
    G::CritDamage,
    G::Lethality,
    G::AttackDamage,
    G::AbilityPower,
];

/// Everything that makes up a fighter's stats.
pub(crate) struct Sources<'s, 'a> {
    pub who: &'s Who,
    pub body: &'s Body,
    pub crit: &'s CritRule,
    pub pace: Option<Pace>,
    /// Flat sums of champion, runes, shards and items.
    pub bag: Bag,
    pub rules: &'s [Rule<'a>],
    /// The champion's own. They read the stats without themselves: Vladimir's health and ability
    /// power feed each other, and the game does not let either count twice.
    pub champion: &'s [Rule<'a>],
}

pub(crate) fn finish(from: &Sources) -> Final {
    let mut bag = from.bag;
    if !from.champion.is_empty() {
        let mut before = from.bag;
        let without = run(from, &mut before);
        for rule in from.champion {
            let (amount, rank, times) = match rule.how {
                How::Add { amount, rank, times, .. } => (amount, rank, times),
                How::Farmed { amount, rank } => (amount, rank, farmed(from.who, &without)),
                How::Share { .. } => continue,
            };
            bag.add(rule.to, value(from.who, &without.stats, &before, amount, rank) * times);
        }
    }
    run(from, &mut bag)
}

fn farmed(who: &Who, known: &Final) -> f64 {
    who.farmed.as_ref().map_or(0.0, |farmed| farmed.count(known))
}

fn run(from: &Sources, bag: &mut Bag) -> Final {
    let adding = |bag: &mut Bag, wanted: &dyn Fn(G) -> bool| {
        for rule in from.rules.iter().filter(|rule| wanted(rule.to)) {
            if let How::Add { amount, rank, times, cap } = rule.how {
                let stats = assemble(from.body, from.crit, bag);
                let most = cap.map_or(f64::MAX, |cap| value(from.who, &stats, bag, cap, rank));
                bag.add(rule.to, value(from.who, &stats, bag, amount, rank).min(most) * times);
            }
        }
    };
    let mut physical = from.who.adaptive_physical;
    for stat in ORDER {
        adding(bag, &|to| to == stat);
        match stat {
            G::AttackDamage => {
                let excess = (bag.get(G::CritChance) * from.crit.chance - 1.0).max(0.0);
                bag.add(G::AttackDamage, excess * from.crit.excess_attack_damage);
                bag.add(G::LifeSteal, excess * from.crit.excess_life_steal);
                if let Some(pace) = &from.pace {
                    let past = past(pace, from.body, bag);
                    bag.add(G::AttackSpeed, -past);
                    bag.add(G::AttackDamage, past * pace.excess_attack_damage);
                }
            }
            G::AbilityPower => {
                adding(bag, &|to| to == G::AdaptiveForce);
                physical = adapt(bag, physical);
            }
            _ => {}
        }
        for rule in from.rules.iter().filter(|rule| rule.to == stat) {
            if let How::Share { scope, share } = rule.how {
                let stats = assemble(from.body, from.crit, bag);
                bag.add(stat, multiplied(&stats, bag, stat, scope) * share);
            }
        }
    }
    adding(bag, &|to| to != G::AdaptiveForce && !ORDER.contains(&to));
    Final {
        stats: assemble(from.body, from.crit, bag),
        physical,
        item_haste: bag.get(G::ItemHaste),
        summoner_haste: bag.get(G::SummonerHaste),
        basic_haste: bag.get(G::BasicHaste),
        ultimate_haste: bag.get(G::UltimateHaste),
        mana_regen: bag.get(G::BaseManaRegenPercent),
        energy: 0.0,
    }
}

/// The bonus attack speed that does nothing for a champion with a limit of its own.
fn past(pace: &Pace, body: &Body, bag: &Bag) -> f64 {
    let useful = (pace.cap - body.base_attack_speed) / body.attack_speed_ratio.max(0.01);
    (body.level_attack_speed + bag.get(G::AttackSpeed) - useful).max(0.0)
}

/// Turns adaptive force into whichever the fighter has more of, and says whether that is attack
/// damage.
fn adapt(bag: &mut Bag, default: bool) -> bool {
    let (attack, ability) = (bag.get(G::AttackDamage), bag.get(G::AbilityPower));
    let physical = if attack == ability { default } else { attack > ability };
    let force = bag.get(G::AdaptiveForce);
    if physical {
        bag.add(G::AttackDamage, force * ADAPTIVE_ATTACK_DAMAGE);
    } else {
        bag.add(G::AbilityPower, force);
    }
    physical
}

/// What a share of `stat` is a share of, in the units the bag adds it in.
fn multiplied(stats: &Stats, bag: &Bag, stat: G, scope: Scope) -> f64 {
    let pick = |total: f64, base: f64| match scope {
        Scope::Total => total,
        Scope::Base => base,
        Scope::Bonus => total - base,
    };
    match stat {
        G::Health => pick(stats.health, stats.base_health),
        G::Mana => pick(stats.mana, stats.base_mana),
        G::Armor => pick(stats.armor, stats.base_armor),
        G::MagicResist => pick(stats.magic_resist, stats.base_magic_resist),
        G::AttackDamage => pick(stats.base_attack_damage + stats.bonus_attack_damage, stats.base_attack_damage),
        // Points of speed are multiplied by the percentages on the way out.
        G::MoveSpeed => pick(stats.move_speed, stats.base_move_speed) / (1.0 + bag.get(G::MoveSpeedPercent)),
        other => bag.get(other),
    }
}
