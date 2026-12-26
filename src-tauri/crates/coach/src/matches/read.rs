//! Reads the folders, a line at a time, and counts each match once however often it is there.

use std::collections::BTreeMap;
use std::path::Path;

use super::record::{Game, Played, TEAM};
use crate::clashes::{files, lines};
use crate::parallel;

/// What came of reading.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Read {
    /// Whole matches, each once.
    pub games: usize,
    pub repeated: usize,
    /// Ten lines that are not a match.
    pub broken: usize,
}

fn read(path: &Path) -> Result<Vec<Game>, String> {
    let mut all = Vec::new();
    let mut ten: Vec<Played> = Vec::new();
    lines(path, &mut |line| {
        ten.push(serde_json::from_str(line).map_err(|e| e.to_string())?);
        if ten.len() == 2 * TEAM {
            let players = std::mem::take(&mut ten);
            all.push(Game { players });
        }
        Ok(())
    })?;
    if ten.is_empty() {
        Ok(all)
    } else {
        Err(format!("{}: ends in the middle of a match", path.display()))
    }
}

/// Every match of the folders, in an order that does not depend on how they are spread over files.
pub fn games(folders: &[&Path], threads: usize) -> Result<(Vec<Game>, Read), String> {
    let mut paths = Vec::new();
    for folder in folders {
        paths.extend(files(folder)?);
    }
    let mut told = Read::default();
    let mut all: BTreeMap<Vec<(String, u32)>, Game> = BTreeMap::new();
    for part in parallel::map(threads, &paths, |path| read(path)) {
        for game in part? {
            if !game.whole() {
                told.broken += 1;
                continue;
            }
            let key = game.key().into_iter();
            let key = key.map(|(name, gold)| (name.to_string(), gold)).collect();
            if all.insert(key, game).is_some() {
                told.repeated += 1;
            }
        }
    }
    told.games = all.len();
    Ok((all.into_values().collect(), told))
}
