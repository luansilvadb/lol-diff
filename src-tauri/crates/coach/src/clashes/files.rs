//! The folder the fights come in: files with a fight in each line.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use crate::draw::Draw;
use crate::parallel;

/// The `.jsonl` files of a folder, always in one order.
pub(crate) fn files(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let told = |e: std::io::Error| format!("{}: {e}", folder.display());
    let all = std::fs::read_dir(folder).map_err(told)?;
    let mut files: Vec<PathBuf> = all.filter_map(|one| Some(one.ok()?.path())).collect();
    files.retain(|path| path.extension().is_some_and(|kind| kind == "jsonl"));
    files.sort();
    if files.is_empty() {
        return Err(format!("{}: no .jsonl files", folder.display()));
    }
    Ok(files)
}

/// Hands over a file line by line.
pub(crate) fn lines(
    path: &Path,
    take: &mut dyn FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    let said = |e: String| format!("{}: {e}", path.display());
    let file = File::open(path).map_err(|e| said(e.to_string()))?;
    for line in BufReader::new(file).lines() {
        let line = line.map_err(|e| said(e.to_string()))?;
        take(&line).map_err(said)?;
    }
    Ok(())
}

/// The matches a folder tells fights of, by their numbers, dealt at random: as many as asked for,
/// or all of them, and the rest. The same seed always deals the same.
pub fn deal(
    folder: &Path,
    count: Option<usize>,
    seed: u64,
    threads: usize,
) -> Result<[BTreeSet<u32>; 2], String> {
    #[derive(serde::Deserialize)]
    struct Numbered {
        #[serde(rename = "match")]
        game: u32,
    }
    let one = |path: &PathBuf| -> Result<BTreeSet<u32>, String> {
        let mut games = BTreeSet::new();
        lines(path, &mut |line| {
            let told = serde_json::from_str::<Numbered>(line).map_err(|e| e.to_string())?;
            games.insert(told.game);
            Ok(())
        })?;
        Ok(games)
    };
    let mut all = BTreeSet::new();
    for part in parallel::map(threads, &files(folder)?, one) {
        all.extend(part?);
    }
    let all: Vec<u32> = all.into_iter().collect();
    let order = Draw::new(seed).shuffled(all.len());
    let count = count.unwrap_or(all.len()).min(all.len());
    let (taken, left) = order.split_at(count);
    Ok([taken, left].map(|some| some.iter().map(|&at| all[at]).collect()))
}
