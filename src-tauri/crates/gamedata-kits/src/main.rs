//! Makes `kits.json` from a folder of already downloaded game files:
//! `gamedata-kits <folder> <out.json>`, the folder holding `lol.stringtable.json` and
//! `characters/<alias>.bin.json`. `gamedata-kits show <champion> [folder]` prints one sheet as
//! text, from the same files.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use gamedata_kits::{coverage, read_champion, readable, Strings};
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

// The name as people type it ("Kai'Sa", "Lee Sin") down to the game's alias.
fn alias(name: &str) -> String {
    let plain: String = name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    match plain.as_str() {
        "wukong" => "monkeyking".to_string(),
        "nunuwillump" => "nunu".to_string(),
        "renataglasc" => "renata".to_string(),
        _ => plain,
    }
}

fn show(champion: &str, folder: &Path) -> Result<(), Box<dyn Error>> {
    let strings = Strings::from_table(&json(&folder.join("lol.stringtable.json"))?);
    let alias = alias(champion);
    let file = json(&folder.join("characters").join(format!("{alias}.bin.json")))?;
    println!("{}", readable(&read_champion(&alias, &file, &strings)?));
    Ok(())
}

// Where the files are kept when the crate is run from the workspace.
const RAW: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/kits/raw");

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args.as_slice() {
        ["show", champion] => show(champion, Path::new(RAW)),
        ["show", champion, folder] => show(champion, Path::new(folder)),
        [folder, out] => run(Path::new(folder), Path::new(out)),
        _ => {
            eprintln!("usage: gamedata-kits <folder with the game's files> <out.json>");
            eprintln!("       gamedata-kits show <champion> [folder]");
            return ExitCode::FAILURE;
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
