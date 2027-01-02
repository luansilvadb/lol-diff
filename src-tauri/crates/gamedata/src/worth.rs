//! What a point of each stat costs in the shop, so that stats can be held against each other.

/// Gold a point of the stat costs; 0 for one that no basic item sells.
pub fn gold_worth(stat: &str) -> f64 {
    match stat {
        "ad" => 35.0,
        "ap" | "armor" => 20.0,
        "mr" => 18.0,
        "hp" => 2.67,
        "as" => 25.0,
        "crit" | "armorPen" | "omnivamp" => 40.0,
        "haste" => 26.7,
        "lethality" | "critDmg" => 30.0,
        "magicPen" => 46.0,
        "magicPenFlat" => 31.0,
        "lifesteal" => 37.5,
        "msPct" => 39.0,
        "hsp" => 66.0,
        "mana" => 1.4,
        "manaRegen" | "hpRegen" => 3.0,
        "tenacity" => 10.0,
        _ => 0.0,
    }
}
