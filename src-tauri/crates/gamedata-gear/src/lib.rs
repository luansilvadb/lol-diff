//! Sheets of what items, runes, shards and summoner spells do in numbers, read from the game's
//! own files so they follow each patch. How an effect works is written by the effect's name; every
//! number comes from the game.

mod auto;
mod calc;
mod detect;
mod error;
mod fallback;
mod items;
mod make;
mod phrases;
mod record;
mod runes;
mod shards;
mod sources;
mod spells;
mod text;
mod written;

use gamedata::gear::Gear;

pub use detect::Finding;
pub use error::GearError;
pub use record::hashed;
pub use sources::{read_json, Sources};
pub use written::{Written, ALL as WRITTEN_BY_HAND};

/// All the sheets of one patch, and what the detectors point at.
pub fn read_gear(sources: &Sources, patch: &str) -> (Gear, Vec<Finding>) {
    let mut findings = Vec::new();
    let items = items::read(sources, &mut findings);
    let gear = Gear {
        patch: patch.to_string(),
        items,
        runes: runes::read(sources, &mut findings),
        shards: shards::read(sources, &mut findings),
        spells: spells::read(sources, &mut findings),
    };
    let items = gear.items.iter().map(|sheet| (&sheet.name, serde_json::to_value(sheet)));
    let runes = gear.runes.iter().map(|sheet| (&sheet.name, serde_json::to_value(sheet)));
    let shards = gear.shards.iter().map(|sheet| (&sheet.name, serde_json::to_value(sheet)));
    let spells = gear.spells.iter().map(|sheet| (&sheet.name, serde_json::to_value(sheet)));
    let written = items.chain(runes).chain(shards).chain(spells);
    findings.extend(written.flat_map(|(name, sheet)| detect::unfed(name, sheet)));
    (gear, findings)
}
