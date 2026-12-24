//! Where the bytes behind a URL come from.

mod dir;
mod http;
mod record;

use std::path::{Path, PathBuf};

pub use dir::DirSource;
pub use http::HttpSource;
pub use record::Recording;

use crate::{paths::safe_join, Result};

pub const DDRAGON: &str = "https://ddragon.leagueoflegends.com";
pub const MERAKI: &str = "https://cdn.merakianalytics.com/riot/lol/resources/latest/en-US";

pub trait Source: Sync {
    /// An error names the URL.
    fn get(&self, url: &str) -> Result<Vec<u8>>;
}

/// The file of a URL in a folder of recorded answers: `<folder>/<host>/<path>`.
pub fn recorded_path(folder: &Path, url: &str) -> Result<PathBuf> {
    safe_join(folder, url.strip_prefix("https://").unwrap_or(url))
}
