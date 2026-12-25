//! Reads the sheets from where the builders leave them.

use std::path::{Path, PathBuf};
use std::time::Instant;

use coach::Typical;
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::{Champion, Kits, GEAR_FILE, KITS_FILE};
use serde::de::DeserializeOwned;
use serde::Serialize;

pub struct Data {
    pub sheets: Sheets,
    pub gear: Gear,
}

/// The `src-tauri` folder.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let told = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(told)?;
    }
    let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(told)
}

/// Where the builders leave the sheets. Whoever compares two versions of them, or measures while
/// they are being made again, names a copy of the folder.
fn sheets() -> PathBuf {
    let named = std::env::var_os("LOLDIFF_SHEETS").map(PathBuf::from);
    named.unwrap_or_else(|| root().join("target"))
}

pub fn data() -> Result<Data, String> {
    let (root, sheets) = (root(), sheets());
    let champions: Vec<Champion> = read(&root.join("../resources/data/champions.json"))?;
    let kits: Kits = read(&sheets.join("kits").join(KITS_FILE))?;
    let gear: Gear = read(&sheets.join("gear").join(GEAR_FILE))?;
    Ok(Data {
        sheets: Sheets::new(&champions, kits, gear.clone()),
        gear,
    })
}

/// The table already made; without one, it is made now and kept.
pub fn typical(data: &Data) -> Result<Typical, String> {
    let named = std::env::var_os("LOLDIFF_TYPICAL").map(PathBuf::from);
    let path = named.unwrap_or_else(|| root().join("target/typical/typical.json"));
    if path.exists() {
        return read(&path);
    }
    eprintln!("no table at {}: making it", path.display());
    let begun = Instant::now();
    let table = super::typical::make(data, coach::ROUNDS);
    write(&path, &table)?;
    eprintln!("made in {:.0} s", begun.elapsed().as_secs_f64());
    Ok(table)
}

/// Threads for work that takes minutes: `usual`, unless whoever shares the machine says so.
pub fn threads(usual: usize) -> usize {
    let named = std::env::var("LOLDIFF_THREADS").ok();
    let named = named.and_then(|text| text.parse().ok());
    named.unwrap_or(usual).max(1)
}

pub fn portuguese() -> Result<serde_json::Value, String> {
    read(&root().join("../resources/data/texts/pt-BR.json"))
}
