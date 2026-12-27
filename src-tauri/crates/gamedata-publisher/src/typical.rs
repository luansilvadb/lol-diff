//! The table of usual builds (typical.json). It takes minutes to work out and comes from four
//! files only: while the numbers in those and the code that reads them stay the same, so does the
//! table, and the stored one is used again.

use std::borrow::Cow;

use coach::Typical;
use gamedata::cdn::FileEntry;
use gamedata::{Champion, ROLES, TYPICAL_FILE};
use gamedata_builder::typical::{make, Sources};
use gamedata_builder::{Error, Result};
use serde_json::Value;

use crate::engine::guarded;
use crate::files::sha256;
use crate::limits::played;
use crate::state::TableMemory;
use crate::Env;

/// A seam for the tests of the robot, which have no minutes and no real sheets.
pub trait TableMaker {
    fn make(&self, files: &Sources, progress: &(dyn Fn(&str) + Sync)) -> Result<Vec<u8>>;
}

/// The planner of the app, on every core of the robot's machine.
pub struct Coach;

impl TableMaker for Coach {
    fn make(&self, files: &Sources, progress: &(dyn Fn(&str) + Sync)) -> Result<Vec<u8>> {
        // Sheets that make it panic are data nobody may get: they are held, not the end of the run.
        guarded(|| make(files, gamedata_builder::typical::threads(), progress))
            .map_err(|reason| Error::Data(format!("the usual builds could not be worked out: {reason}")))
    }
}

// Everything the table depends on, `id` being the code. How often each lane is played moves every
// day and only says for whom to work builds out (`covers`): made again for that, the table would name
// other builds, about as good, for no reason a player could see.
fn made_from(id: &str, files: &Sources) -> Result<String> {
    let mut champions: Vec<serde_json::Map<String, Value>> = serde_json::from_slice(files.champions)?;
    for champion in &mut champions {
        champion.remove("positionRates");
        champion.remove("positions");
    }
    let (kits, gear) = (unproved(files.kits)?, unproved(files.gear)?);
    let parts = [&serde_json::to_vec(&champions)?, &kits[..], &gear[..], files.tested].map(sha256);
    Ok(sha256(format!("{id}\n{}", parts.join("\n")).as_bytes()))
}

// What the proof remembers in a sheet moves with the game's files and changes no build.
fn unproved(sheets: &[u8]) -> Result<Cow<'_, [u8]>> {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(map) => {
                map.remove("proof");
                map.values_mut().for_each(strip);
            }
            Value::Array(list) => list.iter_mut().for_each(strip),
            _ => {}
        }
    }
    if !sheets.windows(8).any(|found| found == b"\"proof\":") {
        return Ok(Cow::Borrowed(sheets));
    }
    let mut value: Value = serde_json::from_slice(sheets)?;
    strip(&mut value);
    Ok(Cow::Owned(serde_json::to_vec(&value)?))
}

// Whether every lane somebody is played in by now has its build. A champion without any has no sheet.
fn covers(table: &[u8], champions: &[u8]) -> bool {
    let (Ok(table), Ok(champions)) = (serde_json::from_slice::<Typical>(table), serde_json::from_slice::<Vec<Champion>>(champions)) else {
        return false;
    };
    let missing = |champion: &Champion| {
        let lanes = table.builds.get(&champion.id);
        lanes.is_some_and(|lanes| ROLES.iter().any(|lane| played(champion, lane) && !lanes.contains_key(*lane)))
    };
    !champions.iter().any(missing)
}

// What the site stores of a table worked out from the same as this one. Gone or damaged, it can be
// made again.
fn stored(env: &Env, made_from: &str, known: Option<&TableMemory>) -> Option<Vec<u8>> {
    let known = known.filter(|known| known.made_from == made_from)?;
    let bytes = std::fs::read(env.site.blob(&known.file)).ok()?;
    (sha256(&bytes) == known.file.sha256).then_some(bytes)
}

/// The table of these files, from the site when `known` is of the same ones, and what to remember
/// of it.
pub(crate) fn reused(env: &Env, id: &str, known: Option<&TableMemory>, files: &Sources) -> Result<(Vec<u8>, TableMemory)> {
    let made_from = made_from(id, files)?;
    let stored = stored(env, &made_from, known).filter(|bytes| covers(bytes, files.champions));
    let bytes = match stored {
        Some(bytes) => {
            (env.progress)("the usual builds are those worked out before");
            bytes
        }
        None => env.table.make(files, env.progress)?,
    };
    let file = FileEntry { path: TYPICAL_FILE.into(), sha256: sha256(&bytes), size: bytes.len() as u64 };
    Ok((bytes, TableMemory { made_from, file }))
}
