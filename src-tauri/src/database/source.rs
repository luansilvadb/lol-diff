//! Where the data is published and how long to wait between looks. Debug builds can change both,
//! to try a release without waiting for the real one; release builds cannot.

use std::time::Duration;

use gamedata_client::DEFAULT_URL;

fn debug_setting(name: &str) -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var(name).ok()
}

pub fn url() -> String {
    debug_setting("LOLDIFF_GAMEDATA_URL").unwrap_or_else(|| DEFAULT_URL.to_string())
}

/// `LOLDIFF_GAMEDATA_INTERVAL` (seconds) caps every wait.
pub fn limit(wait: Duration) -> Duration {
    let cap = debug_setting("LOLDIFF_GAMEDATA_INTERVAL").and_then(|seconds| seconds.parse().ok());
    cap.map_or(wait, |seconds| wait.min(Duration::from_secs(seconds)))
}
