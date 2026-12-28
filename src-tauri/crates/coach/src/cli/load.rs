//! Reads the sheets from where the builders leave them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use coach::draft::Strength;
use coach::tested::Tested;
use coach::Typical;
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::{Champion, DamageType, Kits, GEAR_FILE, KITS_FILE};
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

fn champions() -> Result<Vec<Champion>, String> {
    read(&root().join("../resources/data/champions.json"))
}

/// What each champion deals, by its sheet.
pub fn damage_types() -> Result<HashMap<String, DamageType>, String> {
    let all = champions()?.into_iter();
    Ok(all.map(|one| (one.id, one.damage_type)).collect())
}

/// A table kept with the code, or the one `variable` names.
fn kept<T: DeserializeOwned>(variable: &str, file: &str) -> Result<T, String> {
    let named = std::env::var_os(variable).map(PathBuf::from);
    let kept = || {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join(file)
    };
    read(&named.unwrap_or_else(kept))
}

pub fn strength() -> Result<Strength, String> {
    kept("LOLDIFF_STRENGTH", "strength.json")
}

/// What real players have tried, for the tables made from now on.
pub fn tested() -> Result<Tested, String> {
    kept("LOLDIFF_TESTED", "tested.json")
}

pub fn data() -> Result<Data, String> {
    let (champions, sheets) = (champions()?, sheets());
    let kits: Kits = read(&sheets.join("kits").join(KITS_FILE))?;
    let gear: Gear = read(&sheets.join("gear").join(GEAR_FILE))?;
    Ok(Data {
        sheets: Sheets::new(&champions, kits, gear.clone()),
        gear,
    })
}

/// What the engine reads besides its own code, and may change within a patch.
pub fn engine_files() -> [PathBuf; 4] {
    let resources = root().join("../resources/data");
    let typical = std::env::var_os("LOLDIFF_TYPICAL").map(PathBuf::from);
    [
        sheets().join("kits").join(KITS_FILE),
        sheets().join("gear").join(GEAR_FILE),
        resources.join("champions.json"),
        typical.unwrap_or_else(|| resources.join("typical.json")),
    ]
}

/// The table the app comes with. Another one is named, and made now and kept where there is none.
pub fn typical(data: &Data) -> Result<Typical, String> {
    let Some(path) = std::env::var_os("LOLDIFF_TYPICAL").map(PathBuf::from) else {
        return read(&root().join("../resources/data/typical.json"));
    };
    if path.exists() {
        return read(&path);
    }
    eprintln!("no table at {}: making it", path.display());
    let begun = Instant::now();
    let table = super::typical::make(data, coach::ROUNDS)?;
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
