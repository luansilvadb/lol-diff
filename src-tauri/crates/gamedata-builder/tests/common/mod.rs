//! A network of canned answers and the small world most tests build from it.

#![allow(dead_code, unused_imports)] // Each test file uses a part of it.

mod champion;
mod client;
mod game;
mod records;
mod world;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gamedata_builder::database::Options;
use gamedata_builder::source::{Source, FORK};
use gamedata_builder::{Error, Result};
use serde_json::json;

pub use champion::*;
pub use client::*;
pub use game::*;
pub use records::*;
pub use world::*;

#[derive(Default)]
pub struct FakeSource(pub HashMap<String, String>);

impl Source for FakeSource {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        // The query only tells caches apart, as on the real host.
        let address = url.split_once('?').map_or(url, |(address, _)| address);
        let answer = self.0.get(address).map(|text| text.clone().into_bytes());
        answer.ok_or_else(|| Error::Source { url: url.into(), reason: "offline".into() })
    }
}

/// Without the minutes the tables take.
pub fn options(out: &Path, icons: bool) -> Options<'_> {
    Options { out, icons, typical: &|_| Ok(b"{}".to_vec()), draft: &|_, _| Ok(b"{}".to_vec()) }
}

/// Every source file of patch 15.9 with Ahri alone, whom the fork and the position rates do not
/// know yet.
pub fn network() -> FakeSource {
    let mut files = HashMap::new();
    files.insert(latest_url(), latest("15.9"));
    files.extend(watched("15.9").into_iter().map(|url| (url, "[]".to_string())));
    files.insert(listing_url("15.9"), listing(&["103"]).to_string());
    let summary = json!([{ "id": -1, "alias": "None" }, { "id": 103, "alias": "Ahri" }]);
    files.insert(client_url("15.9", "default", "champion-summary.json"), summary.to_string());
    for locale in ["default", "pt_br"] {
        let each = [
            ("champions/103.json", champion()),
            ("items.json", json!([item(1001)])),
            ("perks.json", perks()),
            ("perkstyles.json", styles()),
            ("summoner-spells.json", summoners()),
        ];
        files.extend(each.map(|(name, value)| (client_url("15.9", locale, name), value.to_string())));
    }
    files.insert(record_url("15.9", "ahri"), record_file("Ahri").to_string());
    let (key, boots) = item_entry(1001, json!({}));
    files.insert(records_url("15.9"), json!({ key: boots }).to_string());
    files.insert(perks_url("15.9"), perk_records().to_string());
    files.insert(shared_url("15.9"), "{}".into());
    files.insert(rift_url("15.9"), rift(&[1001]).to_string());
    for locale in ["en_us", "pt_br"] {
        let entries = json!({ tooltip_key(1001): composed("", ""), "spell_summonerflash_name": "Flash",
            "spell_listtype_cost": "Cost", "game_item_plaintext_1001": "Slightly faster" });
        files.insert(strings_url("15.9", locale), json!({ "entries": entries }).to_string());
    }
    files.insert(statistics_url("15.9"), statistics(&no_rates()));
    files.insert(format!("{FORK}/champions.json"), "{}".into());
    FakeSource(files)
}

/// An empty folder inside the Cargo target directory.
pub fn folder(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}
