//! Reading a state file that is damaged or of another format. All of it can be made again but the
//! lock of a rollback: that is taken over, or the run stops and asks the owner.

use std::path::Path;

use serde::Deserialize;

use super::State;
use crate::{files, Error, Result};

/// Required of every file, also one that reads as a whole: a missing field would pass for "not
/// locked".
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lock {
    pinned: bool,
    rolled_back: Vec<String>,
}

fn unknown(path: &Path, reason: &Error) -> Error {
    // The folder of the file that does not read, which may be that of the format before.
    let format = path.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
    Error::Refused(format!(
        "state.json does not read, so whether a rollback locked publishing cannot be told, and nothing was done. \
         On the gamedata branch, restore robot/{format}/state.json from an earlier commit, or replace its content with \
         {{\"pinned\":true,\"rolledBack\":[]}} if a rollback is in force, or {{\"pinned\":false,\"rolledBack\":[]}} \
         if none is, and run again. ({reason})"
    ))
}

pub(super) fn load(path: &Path, warnings: &mut Vec<String>) -> Result<State> {
    let Lock { pinned, rolled_back } = match files::read_json(path) {
        Ok(Some(lock)) => lock,
        // The robot has not run here yet.
        Ok(None) => return Ok(State::default()),
        Err(reason @ Error::Json { .. }) => return Err(unknown(path, &reason)),
        Err(error) => return Err(error),
    };
    match files::read_json(path) {
        Ok(state) => Ok(state.unwrap_or_default()),
        Err(reason @ Error::Json { .. }) => {
            let kept = if pinned { "the lock of the rollback was kept" } else { "no rollback had locked publishing" };
            warnings.push(format!("state.json did not read and was started over; {kept} ({reason})"));
            Ok(State { pinned, rolled_back, ..State::default() })
        }
        Err(error) => Err(error),
    }
}
