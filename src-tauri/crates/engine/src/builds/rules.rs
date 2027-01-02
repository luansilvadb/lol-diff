//! The twelve rules that move a build to the match: what each finds an item worth against these
//! five, more or less than against an ordinary five. They were written once, with strengths of 1,
//! 2 or 3 that nobody tuned. Held against real purchases they win no less than the most common item,
//! and for boots they win more.

use gamedata::{gold_worth, Item};

use super::scene::Scene;
use crate::attributes::ItemNumbers;

pub(super) struct Rule {
    /// What `reasons` tells it by.
    pub name: &'static str,
    /// Above 0 in favour of the item.
    pub worth: fn(&Item, &Scene) -> f64,
}

/// A stat in thousands of gold, so that the stats can be held against each other.
fn stat(item: &Item, name: &str) -> f64 {
    item.given(name) * gold_worth(name) / 1000.0
}

fn has(item: &Item, effects: &[&str]) -> f64 {
    effects.iter().filter(|effect| item.flag(effect)).count() as f64
}

pub(super) const RULES: [Rule; 12] = [
    Rule { name: "armor", worth: |item, scene| 2.0 * stat(item, "armor") * (scene.foes.physical_gold - scene.foes.magic) },
    Rule { name: "resist", worth: |item, scene| 2.0 * stat(item, "mr") * (scene.foes.magic + scene.foes.magic_gold) },
    Rule { name: "healers", worth: |item, scene| 3.0 * has(item, &["grievous"]) * scene.foes.healers },
    Rule {
        name: "healingCut",
        worth: |item, scene| if scene.healing_cut { -2.0 * has(item, &["grievous"]) } else { 0.0 },
    },
    Rule {
        name: "armored",
        worth: |item, scene| {
            let pierces = stat(item, "armorPen") + has(item, &["armorShred"]);
            2.0 * pierces * scene.physical * (scene.foes.armor + scene.foes.tough)
        },
    },
    Rule {
        name: "resistant",
        worth: |item, scene| {
            let pierces = stat(item, "magicPen") + has(item, &["mrShred"]);
            2.0 * pierces * (1.0 - scene.physical) * (scene.foes.resist + scene.foes.tough)
        },
    },
    Rule { name: "healthy", worth: |item, scene| has(item, &["maxHpDamage"]) * (scene.foes.tough + scene.foes.health) },
    Rule {
        name: "fragile",
        worth: |item, scene| {
            let direct = stat(item, "lethality") + stat(item, "magicPenFlat") + has(item, &["execute"]);
            -direct * scene.foes.tough
        },
    },
    Rule {
        name: "assassins",
        worth: |item, scene| 2.0 * has(item, &["stasis", "revive", "lifeline"]) * scene.frail * scene.foes.assassins,
    },
    Rule {
        name: "control",
        worth: |item, scene| (stat(item, "tenacity") + has(item, &["cleanse", "spellshield"])) * scene.foes.control,
    },
    Rule {
        name: "attackers",
        worth: |item, scene| {
            let attacks = has(item, &["antiCrit", "antiAttackSpeed", "thorns"]) * scene.foes.marksmen;
            attacks + has(item, &["antiCrit"]) * scene.foes.crit
        },
    },
    Rule { name: "shielders", worth: |item, scene| has(item, &["antiShield"]) * scene.foes.shielders },
];
