//! The sheets read from the recordings in `fixtures/`, cut from patch 16.24.

// Each test file uses its own part of these helpers.
#![allow(dead_code)]

use std::path::Path;
use std::sync::OnceLock;

use gamedata::gear::{Effect, Gear, ItemSheet, Piece, RuneSheet, SpellSheet, Stats};
use gamedata::kit::{Factor, Formula, Hit, Scope, Stat};
use gamedata_gear::{read_gear, Finding, Sources};

pub fn gear() -> &'static (Gear, Vec<Finding>) {
    static GEAR: OnceLock<(Gear, Vec<Finding>)> = OnceLock::new();
    GEAR.get_or_init(|| {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let sources = Sources::load(&fixtures.join("raw"), &fixtures.join("app")).expect("recordings load");
        read_gear(&sources, "16.24")
    })
}

/// The items and runes 17.1 changed the reading of, as each of the two patches has them.
pub fn changed(patch: &str) -> Gear {
    read_gear(&changed_sources(patch), patch).0
}

pub fn changed_item(patch: &str, id: u32) -> ItemSheet {
    changed(patch).items.into_iter().find(|item| item.id == id).expect("item recorded")
}

pub fn changed_sources(patch: &str) -> Sources {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/changed").join(patch);
    Sources::load(&folder.join("raw"), &folder.join("app")).expect("recordings load")
}

pub fn item(id: u32) -> &'static ItemSheet {
    gear().0.items.iter().find(|item| item.id == id).expect("item recorded")
}

pub fn rune(id: u32) -> &'static RuneSheet {
    gear().0.runes.iter().find(|rune| rune.id == id).expect("rune recorded")
}

pub fn spell(id: u32) -> &'static SpellSheet {
    gear().0.spells.iter().find(|spell| spell.id == id).expect("spell recorded")
}

pub fn piece<'a>(pieces: &'a [Piece], name: &str) -> &'a Piece {
    pieces.iter().find(|piece| piece.name == name).unwrap_or_else(|| panic!("no piece {name}"))
}

pub fn first_hit(piece: &Piece) -> &Hit {
    let hit = piece.effects.iter().find_map(|effect| match effect {
        Effect::Hit(hit) | Effect::Adaptive(hit) | Effect::Shield { hit, .. } => Some(hit),
        _ => None,
    });
    hit.expect("a piece with an amount")
}

/// The formula's value at `level`, on a champion with round figures: 100 base and 50 bonus attack
/// damage, 200 ability power, 2000 health of which 1000 bonus, 1000 mana.
pub fn at(formula: &Formula, level: u8) -> f64 {
    formula.value(1, level, &|factor| match factor {
        Factor::Stat(stat) => match (stat.stat, stat.scope) {
            (Stat::AttackDamage, Scope::Base) => 100.0,
            (Stat::AttackDamage, Scope::Bonus) => 50.0,
            (Stat::AttackDamage, Scope::Total) => 150.0,
            (Stat::AbilityPower, _) => 200.0,
            (Stat::Health, Scope::Bonus) => 1000.0,
            (Stat::Health, _) => 2000.0,
            (Stat::Mana, _) => 1000.0,
            _ => 0.0,
        },
        _ => 0.0,
    })
}

pub fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-4, "{found} is not {expected}");
}

pub fn stat(stats: &Stats, stat: gamedata::gear::GearStat) -> f64 {
    stats.get(&stat).copied().unwrap_or(0.0)
}
