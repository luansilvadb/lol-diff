//! The sheets as the other crates left them in the workspace.

use std::error::Error;
use std::path::PathBuf;

use fighters::Sheets;
use serde::de::DeserializeOwned;

/// The workspace's folder, two above this crate.
pub fn workspace(path: &str) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(path)
}

fn read<T: DeserializeOwned>(path: &str) -> Result<T, Box<dyn Error>> {
    let path = workspace(path);
    let bytes = std::fs::read(&path).map_err(|why| format!("{}: {why}", path.display()))?;
    Ok(serde_json::from_slice(&bytes).map_err(|why| format!("{}: {why}", path.display()))?)
}

pub fn sheets() -> Result<Sheets, Box<dyn Error>> {
    let champions: Vec<gamedata::Champion> = read("../resources/data/champions.json")?;
    Ok(Sheets::new(&champions, read("target/kits/kits.json")?, read("target/gear/gear.json")?))
}
