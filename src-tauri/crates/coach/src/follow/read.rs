//! Reads the decisions, a champion a file, and deals the matches in two halves.

use std::path::{Path, PathBuf};

use super::record::Decision;
use crate::clashes::{files, lines};
use crate::draw::Draw;

/// The files of a folder, or the one of `champion`.
pub fn champions(folder: &Path, champion: Option<&str>) -> Result<Vec<PathBuf>, String> {
    let mut all = files(folder)?;
    if let Some(wanted) = champion {
        all.retain(|path| name(path).eq_ignore_ascii_case(wanted));
        if all.is_empty() {
            return Err(format!("{}: nothing of {wanted}", folder.display()));
        }
    }
    Ok(all)
}

/// The champion a file is of.
pub fn name(path: &Path) -> &str {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("")
}

/// Every whole decision of a file, in its order.
pub fn decisions(path: &Path) -> Result<Vec<Decision>, String> {
    let mut all = Vec::new();
    lines(path, &mut |line| {
        let one: Decision = serde_json::from_str(line).map_err(|e| e.to_string())?;
        if one.whole() {
            all.push(one);
        }
        Ok(())
    })?;
    Ok(all)
}

/// Whether a match is in the half that stays hidden. The same in every file, whoever is looked at.
pub fn hidden(game: u64, seed: u64) -> bool {
    Draw::new(game ^ seed.rotate_left(32)).unit() < 0.5
}

/// Which decisions of a file are looked at: asking for more goes on from the same ones.
pub fn drawn(count: usize, each: usize, seed: u64) -> Vec<usize> {
    let mut order = Draw::new(seed).shuffled(count);
    order.truncate(each);
    order
}
