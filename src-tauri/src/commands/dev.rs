//! Development switches read from the environment. Read here, for the frontend (any build):
//! - `LOLDIFF_LIVE` (any value, e.g. 1): polls the Live Client Data API without waiting for the
//!   client's game phase (useful with a mock server on `https://127.0.0.1:2999`).
//! - `LOLDIFF_ROSTER=<file.json>`: a match roster (roles, ranks) used instead of the client's,
//!   so no League client is needed for it.
//!
//! Read elsewhere:
//! - `LOLDIFF_USERDATA=<dir>` (any build): the data folder instead of `%APPDATA%\LoL Diff`, so
//!   that settings, history and downloaded data stay apart from the real ones.
//! - `LOLDIFF_GAMEDATA_URL` (debug builds): another copy of the published game data; `http` only
//!   for `127.0.0.1` or `localhost`.
//! - `LOLDIFF_GAMEDATA_INTERVAL=<seconds>` (debug builds): the longest wait between looks for data.

use serde::Serialize;

use crate::error::Result;

#[derive(Serialize)]
pub struct DevOptions {
    live: bool,
    /// The roster file's JSON text.
    roster: Option<String>,
}

#[tauri::command]
pub fn dev_options() -> Result<DevOptions> {
    let live = std::env::var_os("LOLDIFF_LIVE").is_some();
    let roster = match std::env::var_os("LOLDIFF_ROSTER") {
        Some(file) => Some(std::fs::read_to_string(file)?),
        None => None,
    };
    Ok(DevOptions { live, roster })
}
