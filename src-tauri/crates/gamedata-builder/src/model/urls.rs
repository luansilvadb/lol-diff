//! Every address the builder reads. The files of a patch come from its numbered folder only:
//! `latest` may already hold another patch than the rest of the database.

use gamedata::FALLBACK_LOCALE;

use crate::source::{CDRAGON, FORK};

const CLIENT: &str = "plugins/rcp-be-lol-game-data/global";
const STATISTICS: &str = "plugins/rcp-fe-lol-champion-statistics/global/default";
/// What the client's own files put before the paths of its pictures.
const CLIENT_ASSETS: &str = "/lol-game-data/assets/";

/// The client keeps English in its default folder.
fn client_locale(locale: &str) -> String {
    if locale == FALLBACK_LOCALE {
        "default".into()
    } else {
        locale.to_lowercase()
    }
}

fn client_folder(patch: &str, locale: &str) -> String {
    format!("{CDRAGON}/{patch}/{CLIENT}/{}/v1", client_locale(locale))
}

/// One of the client's files, such as "items.json", in a data locale.
pub fn client_file(patch: &str, locale: &str, name: &str) -> String {
    format!("{}/{name}", client_folder(patch, locale))
}

/// The folder of the champion files. It is not requested: an error about the files as a whole
/// names it.
pub fn champions_folder(patch: &str, locale: &str) -> String {
    format!("{}/champions/", client_folder(patch, locale))
}

pub fn champion_file(patch: &str, locale: &str, key: u32) -> String {
    format!("{}/champions/{key}.json", client_folder(patch, locale))
}

/// The game's record of a champion, named after its alias.
pub fn champion_record(patch: &str, alias: &str) -> String {
    let name = alias.to_lowercase();
    format!("{CDRAGON}/{patch}/game/data/characters/{name}/{name}.bin.json")
}

pub fn item_records(patch: &str) -> String {
    format!("{CDRAGON}/{patch}/game/items.cdtb.bin.json")
}

pub fn perk_records(patch: &str) -> String {
    format!("{CDRAGON}/{patch}/game/perks.cdtb.bin.json")
}

/// The game's records of what no champion or item owns, the summoner spells among them.
pub fn shared_records(patch: &str) -> String {
    format!("{CDRAGON}/{patch}/game/shared.cdtb.bin.json")
}

/// The records of Summoner's Rift: what each of its modes sells and which spells it offers.
pub fn rift_records(patch: &str) -> String {
    format!("{CDRAGON}/{patch}/game/data/maps/shipping/map11/map11.bin.json")
}

/// The game's strings in one data locale. Every locale keeps them under `menu/en_us`: the path
/// named after the locale answers with a web page.
pub fn strings(patch: &str, locale: &str) -> String {
    format!("{CDRAGON}/{patch}/game/{}/data/menu/en_us/lol.stringtable.json", locale.to_lowercase())
}

/// The script of the client that carries how often each champion is picked in each position.
pub fn statistics(patch: &str) -> String {
    format!("{CDRAGON}/{patch}/{STATISTICS}/rcp-fe-lol-champion-statistics.js")
}

pub fn fork_champions() -> String {
    format!("{FORK}/champions.json")
}

/// A picture a client file names, such as "/lol-game-data/assets/ASSETS/Items/Icons2D/x.png".
pub fn client_asset(patch: &str, path: &str) -> String {
    let inside = path.to_lowercase().replace(CLIENT_ASSETS, "");
    format!("{CDRAGON}/{patch}/{CLIENT}/default/{inside}")
}

/// The game's own texture of a path its records name, such as "ASSETS/Characters/x.dds".
pub fn game_texture(patch: &str, path: &str) -> String {
    let path = path.to_lowercase();
    let stem = path.rsplit_once('.').map_or(path.as_str(), |(stem, _)| stem);
    format!("{CDRAGON}/{patch}/game/{stem}.png")
}

/// The list of a folder of the patch, with the date and size of each file in it. Unlike the
/// files, a list is made up on request and never comes from a cache.
pub fn listing(patch: &str, folder: &str) -> String {
    if folder.is_empty() {
        format!("{CDRAGON}/json/{patch}/")
    } else {
        format!("{CDRAGON}/json/{patch}/{folder}/")
    }
}

/// The folder of the default champion files within a patch, for `listing`.
pub fn champion_files_path() -> String {
    format!("{CLIENT}/default/v1/champions")
}

/// The folders, within a patch, that hold the files read, for `listing`.
pub fn watched_folders(locales: impl Iterator<Item = &'static str>) -> Vec<String> {
    let mut folders: Vec<String> = ["", "game", "game/data/maps/shipping/map11", STATISTICS].map(String::from).into();
    for locale in locales {
        folders.push(format!("game/{}/data/menu/en_us", locale.to_lowercase()));
        folders.push(format!("{CLIENT}/{}/v1", client_locale(locale)));
        folders.push(format!("{CLIENT}/{}/v1/champions", client_locale(locale)));
    }
    folders
}
