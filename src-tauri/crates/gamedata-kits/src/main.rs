//! Makes `kits.json` from a folder of already downloaded game files:
//! `gamedata-kits <folder> <out.json>`, the folder holding `lol.stringtable.json` and
//! `characters/<alias>.bin.json`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use gamedata_kits::{coverage, read_champion, Strings};
use serde_json::Value as Json;

fn json(path: &Path) -> Result<Json, Box<dyn Error>> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?)
}

fn champion_files(folder: &Path) -> Result<Vec<(String, PathBuf)>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder.join("characters"))? {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".bin.json"));
        if let Some(alias) = name {
            files.push((alias.to_string(), path.clone()));
        }
    }
    files.sort();
    Ok(files)
}

fn run(folder: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    let strings = Strings::from_table(&json(&folder.join("lol.stringtable.json"))?);
    let mut kits = BTreeMap::new();
    for (alias, path) in champion_files(folder)? {
        match read_champion(&alias, &json(&path)?, &strings) {
            Ok(kit) => {
                kits.insert(alias, kit);
            }
            Err(why) => eprintln!("{why}"),
        }
    }
    let written = serde_json::to_vec(&kits)?;
    std::fs::write(out, &written)?;
    println!("{} sheets, {} bytes, {:.1} s", kits.len(), written.len(), start.elapsed().as_secs_f64());
    println!("{}", coverage(kits.values()));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, out] = args.as_slice() else {
        eprintln!("usage: gamedata-kits <folder with the game's files> <out.json>");
        return ExitCode::FAILURE;
    };
    match run(Path::new(folder), Path::new(out)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
