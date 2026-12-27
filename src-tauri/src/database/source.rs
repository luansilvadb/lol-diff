//! Which bases the app chooses from, where the data is published and how long to wait between
//! looks. Debug builds can change the last two, to try a release without waiting for the real one;
//! release builds cannot.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gamedata_client::{Bases, DEFAULT_URL};

use super::FOLDER;

fn debug_setting(name: &str) -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var(name).ok()
}

/// `root` is the data folder. Whoever runs a debug build (`npm start`) over a base they built
/// (`npm run fetch-data -- --local`) wants to see that one; the installed app follows what is published.
pub fn bases(root: &Path, bundled: PathBuf) -> Bases {
    Bases::new(root.join(FOLDER), bundled).local_first(cfg!(debug_assertions))
}

pub fn url() -> String {
    debug_setting("LOLDIFF_GAMEDATA_URL").unwrap_or_else(|| DEFAULT_URL.to_string())
}

/// `LOLDIFF_GAMEDATA_INTERVAL` (seconds) caps every wait.
pub fn limit(wait: Duration) -> Duration {
    let cap = debug_setting("LOLDIFF_GAMEDATA_INTERVAL").and_then(|seconds| seconds.parse().ok());
    cap.map_or(wait, |seconds| wait.min(Duration::from_secs(seconds)))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gamedata_client::{seal, Manifest, Origin};

    use super::*;

    /// A base as `npm run fetch-data -- --local` leaves it.
    fn build(dir: &Path) -> Manifest {
        fs::create_dir_all(dir).unwrap();
        for name in ["champions.json", "strength.json", "tested.json"] {
            fs::write(dir.join(name), "[]").unwrap();
        }
        fs::write(dir.join("meta.json"), r#"{"version":"16.1.1","builtAt":"","champions":0,"items":0}"#).unwrap();
        seal(dir).unwrap()
    }

    // Both answers are checked by running the tests with and without `--release`.
    #[test]
    fn a_local_base_wins_over_a_downloaded_one_only_in_a_debug_build() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-source");
        let _ = fs::remove_dir_all(&root);
        build(&root.join("database"));
        let downloaded = root.join(FOLDER).join("1");
        let published = Manifest { release: 1, ..build(&downloaded) };
        fs::write(downloaded.join("manifest.json"), serde_json::to_vec(&published).unwrap()).unwrap();

        let shown = bases(&root, root.join("database")).active().unwrap();

        let wanted = if cfg!(debug_assertions) { (0, Origin::Bundled) } else { (1, Origin::Installed) };
        assert_eq!((shown.release(), shown.origin), wanted);
    }
}
