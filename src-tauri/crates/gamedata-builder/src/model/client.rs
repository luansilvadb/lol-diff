//! The client's files of items, runes and summoner spells, in one language.

use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::value::RawValue;

use super::{json, lenient, urls};
use crate::source::Source;
use crate::Result;

/// items.json.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientItem {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub categories: Vec<String>,
    /// The recipe's own cost.
    pub price: f64,
    pub price_total: f64,
    pub from: Vec<u32>,
    pub to: Vec<u32>,
    pub in_store: bool,
    pub required_champion: String,
    pub required_ally: String,
    pub icon_path: String,
}

/// perks.json: the runes and stat shards.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientPerk {
    pub id: u32,
    pub name: String,
    pub short_desc: String,
    pub icon_path: String,
}

/// One tree of perkstyles.json.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientStyle {
    pub id: u32,
    pub name: String,
    pub icon_path: String,
    pub slots: Vec<StyleSlot>,
}

#[derive(Deserialize)]
pub struct StyleSlot {
    #[serde(rename = "type")]
    pub kind: String,
    pub perks: Vec<u32>,
}

/// summoner-spells.json.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientSummoner {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub cooldown: f64,
    pub game_modes: Vec<String>,
    pub icon_path: String,
}

#[derive(Deserialize)]
struct Styles {
    styles: Vec<ClientStyle>,
}

/// The client files of one language but the champions'.
pub struct ClientFiles {
    pub items: HashMap<u32, ClientItem>,
    pub perks: HashMap<u32, ClientPerk>,
    pub styles: Vec<ClientStyle>,
    pub summoners: Vec<ClientSummoner>,
}

// A list whose entries are read one by one (see `lenient`).
fn entries<T: DeserializeOwned>(source: &dyn Source, url: &str, warnings: &mut Vec<String>) -> Result<Vec<T>> {
    let list: Vec<Box<RawValue>> = json(source, url)?;
    let parsed = list.iter().enumerate().map(|(at, raw)| (format!("#{at:04}"), serde_json::from_str(raw.get())));
    let name = url.rsplit('/').next().unwrap_or(url);
    let mut read: Vec<(String, T)> =
        lenient::keep_readable(&format!("CommunityDragon {name}"), url, parsed, warnings)?.into_iter().collect();
    // Back in the order of the file.
    read.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(read.into_iter().map(|(_, entry)| entry).collect())
}

pub(super) fn load(source: &dyn Source, patch: &str, locale: &str, warnings: &mut Vec<String>) -> Result<ClientFiles> {
    let url = |name: &str| urls::client_file(patch, locale, name);
    let items = entries::<ClientItem>(source, &url("items.json"), warnings)?;
    let perks = entries::<ClientPerk>(source, &url("perks.json"), warnings)?;
    Ok(ClientFiles {
        items: items.into_iter().map(|item| (item.id, item)).collect(),
        perks: perks.into_iter().map(|perk| (perk.id, perk)).collect(),
        styles: json::<Styles>(source, &url("perkstyles.json"))?.styles,
        summoners: entries(source, &url("summoner-spells.json"), warnings)?,
    })
}
