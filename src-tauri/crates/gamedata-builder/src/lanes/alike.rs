//! Which champions and which items are most like another: what is new starts from what they do.

use std::collections::BTreeMap;

use gamedata::{gold_worth, Champion, DamageType, Item};

/// What something is, as so much of each of its sides.
pub(super) type Sides = BTreeMap<String, f64>;

/// An effect counts as much as this share of a thousand gold of stats.
const EFFECT: f64 = 0.4;

pub(super) fn champion_sides(champion: &Champion) -> Sides {
    let mut sides: Sides = champion.tags.iter().map(|tag| (tag.clone(), 1.0)).collect();
    let damage = match champion.damage_type {
        DamageType::Ap => "magic",
        DamageType::Ad => "physical",
    };
    sides.insert(damage.into(), 1.5);
    sides.insert(champion.attack_type.clone(), 1.0);
    // The game's own scores go from 1 to 3.
    for name in ["damage", "toughness", "control", "mobility", "utility"] {
        let score = champion.ratings.get(name).copied().unwrap_or(1.0);
        sides.insert(name.into(), (score - 1.0) / 2.0);
    }
    for name in ["heal", "shield"] {
        sides.insert(name.into(), champion.traits.get(name).copied().unwrap_or(0.0) / 2.0);
    }
    sides
}

pub(super) fn item_sides(item: &Item) -> Sides {
    let stats = item.features.stats.iter().map(|(stat, value)| (stat.clone(), value * gold_worth(stat) / 1000.0));
    let effects = item.features.flags.iter().filter(|(_, has)| **has).map(|(effect, _)| (format!("effect {effect}"), EFFECT));
    stats.chain(effects).collect()
}

/// 1 for the same proportions, 0 for nothing in common.
pub(super) fn likeness(one: &Sides, other: &Sides) -> f64 {
    let length = |sides: &Sides| sides.values().map(|side| side * side).sum::<f64>().sqrt();
    let common: f64 = one.iter().filter_map(|(name, side)| Some(side * other.get(name)?)).sum();
    let lengths = length(one) * length(other);
    if lengths > 0.0 { common / lengths } else { 0.0 }
}

/// `all` from the most like `one` to the least; of equals, the first.
pub(super) fn nearest<'a, T>(one: &Sides, all: impl Iterator<Item = (&'a T, &'a Sides)>) -> Vec<&'a T> {
    let mut all: Vec<(&T, f64)> = all.map(|(what, sides)| (what, likeness(one, sides))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    all.into_iter().map(|(what, _)| what).collect()
}
