//! How much an item is worth to an item style: gold value of its stats under the style's weights
//! and a bonus for proven core items, plus its buy order and what it cannot be bought with.
//! Its value against the enemy threats is in situational.rs.

use gamedata::{Champion, Item};

use super::core_items::core_items;
use super::weights::weight;
use crate::attributes::ItemNumbers;
use crate::js::{descending, or_zero};
use crate::ItemStyle;

fn gold_per_point(stat: &str) -> f64 {
    match stat {
        "ad" => 35.0,
        "ap" | "armor" => 20.0,
        "mr" => 18.0,
        "hp" => 2.67,
        "as" => 25.0,
        "crit" | "armorPen" | "omnivamp" => 40.0,
        "haste" => 26.7,
        "lethality" => 30.0,
        "magicPen" => 46.0,
        "magicPenFlat" => 31.0,
        "lifesteal" => 37.5,
        "mana" => 1.4,
        "manaRegen" | "hpRegen" => 3.0,
        "hsp" => 66.0,
        "tenacity" => 10.0,
        "msPct" => 39.0,
        _ => 0.0,
    }
}

pub fn core_bonus(item: &Item, cls: ItemStyle) -> f64 {
    core_items(cls).iter().position(|name| *name == item.name_en).map_or(0.0, |i| 1.6 - i as f64 * 0.08)
}

/// The stat value in thousands of gold and the three stats that give the most.
pub fn base_score(item: &Item, cls: ItemStyle, champ: &Champion) -> (f64, Vec<String>) {
    let mut score = 0.0;
    let mut contributions: Vec<(&str, f64)> = Vec::new();
    for (stat, &value) in &item.features.stats {
        let part = or_zero(weight(cls, stat)) * value * gold_per_point(stat);
        if part > 0.0 {
            contributions.push((stat, part));
        }
        score += part;
    }
    if champ.resource != "MANA" && item.gives("mana") {
        score *= 0.35;
    }
    contributions.sort_by(|a, b| descending(a.1, b.1));
    let mut top: Vec<String> = Vec::new();
    for (stat, _) in contributions.into_iter().take(3) {
        let name = if stat == "magicPenFlat" { "magicPen" } else { stat };
        if !top.iter().any(|seen| seen == name) {
            top.push(name.to_string());
        }
    }
    (score / 1000.0, top)
}

/// Buy-order rank: % penetration and multiplier items go last.
pub fn late_item(item: &Item) -> u8 {
    if item.gives("magicPen") || item.stat("armorPen") >= 30.0 {
        2
    } else {
        u8::from(item.features.stats.len() == 1 && (item.stat("ap") >= 120.0 || item.stat("ad") >= 60.0))
    }
}

/// Two items that share a unique passive (or are both stasis, anti-heal or lifeline) do not stack.
pub fn conflicts(item: &Item, chosen: &[&Item]) -> bool {
    let own = |passive: &String| passive != "ACTIVE" && item.features.passives.contains(passive);
    chosen.iter().any(|c| {
        c.features.passives.iter().any(own)
            || ["grievous", "stasis", "lifeline"].iter().any(|flag| c.flag(flag) && item.flag(flag))
    })
}
