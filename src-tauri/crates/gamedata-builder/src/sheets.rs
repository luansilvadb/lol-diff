//! kits.json and gear.json: the combat sheets, read from the same files as the rest of the
//! database, so both are always of one patch. A champion or item left without a sheet does not stop
//! the build: the robot decides whether such a database goes out.

use std::panic::{catch_unwind, AssertUnwindSafe};

use gamedata::gear::Gear;
use gamedata::kit::Kit;
use gamedata::{kit_key, Kits};
use gamedata_gear::{read_gear, Sources};
use gamedata_kits::{read_champion, Strings};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use crate::assemble::Records;
use crate::model::{self, Inputs, SourceChampion, StringTable};
use crate::Result;

pub(crate) struct SheetFiles {
    pub kits: Vec<u8>,
    pub gear: Vec<u8>,
}

fn value(bytes: &[u8]) -> serde_json::Result<Value> {
    model::parse(bytes)
}

// A number that is not finite is written as null, which would make the whole file unreadable.
fn reads_back<T: Serialize + DeserializeOwned>(sheet: &T) -> bool {
    serde_json::to_vec(sheet).is_ok_and(|bytes| serde_json::from_slice::<T>(&bytes).is_ok())
}

fn sources(inputs: &Inputs, records: &Records, english: &StringTable) -> Result<Sources> {
    // The stats the client shows the player, which check what was read.
    let mut shown: Vec<_> = inputs.english.items.values().collect();
    shown.sort_by_key(|item| item.id);
    let shown = shown.iter().map(|item| json!({ "id": item.id, "description": item.description }));
    Ok(Sources {
        items: value(&inputs.files.items)?,
        perks: value(&inputs.files.perks)?,
        shared: value(&inputs.files.shared)?,
        strings: Strings::new(english.entries().map(|(key, text)| (key.clone(), text.clone()))),
        client_items: shown.collect(),
        app_items: serde_json::to_value(records.items)?,
        app_runes: serde_json::to_value(records.runes)?,
        app_spells: serde_json::to_value(records.summoners)?,
    })
}

// A panic over one champion's file must not keep the whole database from being built.
fn kit(champion: &SourceChampion, strings: &Strings) -> std::result::Result<Kit, String> {
    let file = value(&champion.bin).map_err(|e| e.to_string())?;
    let read = catch_unwind(AssertUnwindSafe(|| read_champion(&kit_key(&champion.id), &file, strings)));
    let kit = read.map_err(|_| "the reading panicked".to_string())?.map_err(|e| e.to_string())?;
    if !reads_back(&kit) {
        return Err("it holds a number that is not finite".into());
    }
    Ok(kit)
}

fn kits(champions: &[SourceChampion], strings: &Strings, warnings: &mut Vec<String>) -> Kits {
    let mut kits = Kits::new();
    for champion in champions {
        match kit(champion, strings) {
            Ok(kit) => {
                kits.insert(kit_key(&champion.id), kit);
            }
            Err(why) => warnings.push(format!("champion {}: no combat sheet: {why}", champion.id)),
        }
    }
    kits
}

fn leave_out_unreadable<T: Serialize + DeserializeOwned>(sheets: &mut Vec<T>, kind: &str, warnings: &mut Vec<String>) {
    let before = sheets.len();
    sheets.retain(reads_back);
    let left_out = before - sheets.len();
    if left_out > 0 {
        warnings.push(format!("{left_out} {kind} sheets left out: they hold a number that is not finite"));
    }
}

fn gear(sources: &Sources, patch: &str, warnings: &mut Vec<String>) -> Gear {
    // The findings are for whoever works on the reading: each sheet carries its own review.
    let Ok((mut gear, _findings)) = catch_unwind(AssertUnwindSafe(|| read_gear(sources, patch))) else {
        warnings.push("no item, rune or spell sheets: the reading panicked".into());
        return Gear { patch: patch.to_string(), ..Gear::default() };
    };
    leave_out_unreadable(&mut gear.items, "item", warnings);
    leave_out_unreadable(&mut gear.runes, "rune", warnings);
    leave_out_unreadable(&mut gear.shards, "shard", warnings);
    leave_out_unreadable(&mut gear.spells, "spell", warnings);
    gear
}

pub(crate) fn sheets(
    inputs: &Inputs,
    records: &Records,
    english: &StringTable,
    patch: &str,
    warnings: &mut Vec<String>,
) -> Result<SheetFiles> {
    let sources = sources(inputs, records, english)?;
    let kits = kits(&inputs.champions.all, &sources.strings, warnings);
    let gear = gear(&sources, patch, warnings);
    Ok(SheetFiles { kits: serde_json::to_vec(&kits)?, gear: serde_json::to_vec(&gear)? })
}
