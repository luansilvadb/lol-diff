//! The files the sheets are read from: the game's records and strings, and the app's own lists.

use std::path::Path;

use gamedata_kits::Strings;
use serde_json::Value as Json;

use crate::error::GearError;

pub struct Sources {
    /// `game/items.cdtb.bin.json`.
    pub items: Json,
    /// `game/perks.cdtb.bin.json`.
    pub perks: Json,
    /// `game/shared.cdtb.bin.json`, which holds the summoner spells.
    pub shared: Json,
    pub strings: Strings,
    /// The client's `items.json`, the stats shown to the player.
    pub client_items: Json,
    /// The app's lists, which say what needs a sheet.
    pub app_items: Json,
    pub app_runes: Json,
    pub app_spells: Json,
}

pub fn read_json(path: &Path) -> Result<Json, GearError> {
    let shown = path.display().to_string();
    let bytes = std::fs::read(path).map_err(|source| GearError::Read { path: shown.clone(), source })?;
    let body = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    serde_json::from_slice(body).map_err(|source| GearError::Json { path: shown, source })
}

impl Sources {
    pub fn load(raw: &Path, app: &Path) -> Result<Self, GearError> {
        let game = |name: &str| read_json(&raw.join(name));
        let list = |name: &str| read_json(&app.join(name));
        Ok(Self {
            items: game("items.cdtb.bin.json")?,
            perks: game("perks.cdtb.bin.json")?,
            shared: game("shared.cdtb.bin.json")?,
            strings: Strings::from_table(&game("strings.en_us.json")?),
            client_items: game("client.default.items.json")?,
            app_items: list("items.json")?,
            app_runes: list("runes.json")?,
            app_spells: list("summoners.json")?,
        })
    }
}
