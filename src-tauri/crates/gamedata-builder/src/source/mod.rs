//! Where the bytes behind a URL come from.

mod dir;
mod http;
mod parallel;
mod record;

use std::path::{Path, PathBuf};

pub use dir::DirSource;
pub use http::HttpSource;
pub use record::Recording;

pub(crate) use parallel::get_all;

use crate::{paths::safe_join, Result};

pub const DDRAGON: &str = "https://ddragon.leagueoflegends.com";
/// Meraki Analytics, which stopped updating: only the item effects still come from it.
pub const MERAKI: &str = "https://cdn.merakianalytics.com/riot/lol/resources/latest/en-US";
/// A daily updated fork (MIT) of the generator behind Meraki's champions file, in the same format.
pub const FORK: &str =
    "https://raw.githubusercontent.com/Timmsy1998/lolstaticdata/master/public/riot/lol/resources/latest/en-US";
/// The files extracted from the game, in a folder per patch.
pub const CDRAGON: &str = "https://raw.communitydragon.org";

pub trait Source: Sync {
    /// An error names the URL.
    fn get(&self, url: &str) -> Result<Vec<u8>>;
}

/// The file of a URL in a folder of recorded answers: `<folder>/<host>/<path>`.
pub fn recorded_path(folder: &Path, url: &str) -> Result<PathBuf> {
    let path = url.strip_prefix("https://").unwrap_or(url);
    // The listing of a folder ends in a slash, which names no file.
    match path.strip_suffix('/') {
        Some(listed) => safe_join(folder, &format!("{listed}/index.json")),
        None => safe_join(folder, path),
    }
}
