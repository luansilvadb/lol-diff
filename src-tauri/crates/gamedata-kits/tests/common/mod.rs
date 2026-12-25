//! Sheets built from the trimmed recordings of the game's files in `fixtures/`.
// Each test file uses its own part of these.
#![allow(dead_code)]

use std::path::PathBuf;

use gamedata::kit::{Ability, Factor, Formula, Hit, Kit, Scope, Slot, Stat};
use gamedata_kits::{read_champion, Strings};
use serde_json::Value as Json;

/// Round numbers, so that a term's share is easy to tell apart in a sum.
pub fn plain(factor: &Factor) -> f64 {
    let Factor::Stat(found) = factor else {
        return 0.0;
    };
    match (found.stat, found.scope) {
        (Stat::AbilityPower, _) => 100.0,
        (Stat::AttackDamage, Scope::Bonus) => 50.0,
        (Stat::AttackDamage, _) => 150.0,
        (Stat::Armor | Stat::MagicResist, Scope::Bonus) => 40.0,
        (Stat::Health, Scope::Bonus) => 500.0,
        (Stat::Health | Stat::CurrentHealth | Stat::MissingHealth, _) => 2000.0,
        (Stat::Mana, _) => 100.0,
        (Stat::CritDamage, _) => 2.0,
        (Stat::CooldownMultiplier, _) => 1.0,
        _ => 0.0,
    }
}

fn fixture(name: &str) -> Json {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn kit(champion: &str) -> Kit {
    let strings = Strings::from_table(&fixture("lol.stringtable.json"));
    let file = fixture(&format!("characters/{champion}.bin.json"));
    read_champion(champion, &file, &strings).unwrap_or_else(|e| panic!("{e}"))
}

pub fn ability(kit: &Kit, slot: Slot) -> &Ability {
    let found = kit.abilities.iter().find(|a| a.slot == slot && a.form.is_none());
    found.unwrap_or_else(|| panic!("{} has no {slot:?}", kit.champion))
}

pub fn hit<'a>(ability: &'a Ability, source: &str) -> &'a Hit {
    let found = ability.hits.iter().find(|h| h.source == source);
    found.unwrap_or_else(|| panic!("no hit {source} in {:?}: {:#?}", ability.slot, ability.hits))
}

/// The value at a rank and champion level with the round stats of `plain`.
pub fn at(formula: &Formula, rank: u8, level: u8) -> f64 {
    formula.value(rank, level, &plain)
}

pub fn close(found: f64, wanted: f64) {
    assert!((found - wanted).abs() < 0.01, "{found} is not {wanted}");
}
