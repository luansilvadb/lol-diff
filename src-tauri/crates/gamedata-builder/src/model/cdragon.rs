//! CommunityDragon's copy of the game's own files: where they are and the parts the builder
//! reads. Each patch has its own folder.

use serde::Deserialize;

use super::versions_url;
use crate::source::CDRAGON;
use crate::{Error, Result};

const CHAMPIONS: &str = "plugins/rcp-be-lol-game-data/global/default/v1/champions";
const STATISTICS: &str =
    "plugins/rcp-fe-lol-champion-statistics/global/default/rcp-fe-lol-champion-statistics.js";

/// The folder of a Data Dragon version: "16.24.1" is in "16.24". Never `latest`, which may hold
/// another patch than the rest of the database.
fn patch(version: &str) -> Result<String> {
    let number = |part: &&str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = version.split('.');
    match (parts.next().filter(number), parts.next().filter(number)) {
        (Some(major), Some(minor)) => Ok(format!("{major}.{minor}")),
        _ => Err(Error::Shape { url: versions_url(), reason: format!("\"{version}\" is not a patch number") }),
    }
}

/// The folder of the champion files. It is not requested: an error about the files as a whole
/// names it.
pub(super) fn champions_folder(version: &str) -> Result<String> {
    Ok(format!("{CDRAGON}/{}/{CHAMPIONS}/", patch(version)?))
}

/// The list of the champion files of a version, with the date and size of each.
pub fn champion_listing_url(version: &str) -> Result<String> {
    Ok(format!("{CDRAGON}/json/{}/{CHAMPIONS}/", patch(version)?))
}

/// The game's file of one champion, by its numeric key.
pub(super) fn champion_url(version: &str, key: &str) -> Result<String> {
    Ok(format!("{CDRAGON}/{}/{CHAMPIONS}/{key}.json", patch(version)?))
}

/// The script of the client that carries how often each champion is picked in each position.
pub(super) fn statistics_url(version: &str) -> Result<String> {
    Ok(format!("{CDRAGON}/{}/{STATISTICS}", patch(version)?))
}

/// The game's records of every item.
pub fn items_url(version: &str) -> Result<String> {
    Ok(format!("{CDRAGON}/{}/game/items.cdtb.bin.json", patch(version)?))
}

/// The game's strings in one Data Dragon locale. Every locale keeps them under `menu/en_us`: the
/// path named after the locale answers with a web page.
pub fn strings_url(version: &str, locale: &str) -> Result<String> {
    let locale = locale.to_lowercase();
    Ok(format!("{CDRAGON}/{}/game/{locale}/data/menu/en_us/lol.stringtable.json", patch(version)?))
}

/// One file of the listing.
#[derive(Deserialize)]
pub(super) struct Listed {
    pub name: String,
}

/// One champion as the game describes it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameChampion {
    pub tactical_info: TacticalInfo,
    pub playstyle_info: PlaystyleInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticalInfo {
    pub damage_type: GameDamage,
    pub attack_type: AttackType,
    pub difficulty: f64,
}

/// The damage a champion deals, as the game names it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(from = "String")]
pub enum GameDamage {
    Magic,
    Physical,
    Mixed,
    /// A name this code does not know.
    Other(String),
}

impl From<String> for GameDamage {
    fn from(name: String) -> Self {
        match name.as_str() {
            "kMagic" => Self::Magic,
            "kPhysical" => Self::Physical,
            "kMixed" => Self::Mixed,
            _ => Self::Other(name),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackType {
    Melee,
    Ranged,
}

/// Scores from 0 to 3.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaystyleInfo {
    pub damage: f64,
    pub durability: f64,
    pub crowd_control: f64,
    pub mobility: f64,
    pub utility: f64,
}
