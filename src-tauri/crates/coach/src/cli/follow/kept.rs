//! Answers kept between runs, a file for each champion: asking takes minutes and counting takes
//! seconds.

use std::collections::BTreeMap;
use std::path::PathBuf;

use coach::follow::drawn;
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::asked::Asked;
use crate::cli::load::{read, root, write};

/// Answers by the place of the decision in its file. None where there was nothing to say.
pub type Answers<T> = BTreeMap<usize, Option<T>>;

pub fn folder() -> PathBuf {
    root().join("target/auditoria/conselho")
}

pub struct Kept<T> {
    path: PathBuf,
    pub all: Answers<T>,
}

impl<T: Serialize + DeserializeOwned> Kept<T> {
    /// What was answered before, with `--kept`.
    pub fn open(asked: &Asked, (kind, champion): (&str, &str)) -> Result<Kept<T>, String> {
        let path = folder().join(kind).join(format!("{champion}.json"));
        let all = if asked.kept && path.exists() {
            read(&path)?
        } else {
            Answers::new()
        };
        Ok(Kept { path, all })
    }

    /// Asks about those of `places` that were not asked about yet.
    pub fn ask(
        &mut self,
        places: &[usize],
        ask: impl Fn(&[usize]) -> Vec<Option<T>>,
    ) -> Result<(), String> {
        let new = places.iter().copied();
        let new: Vec<usize> = new.filter(|at| !self.all.contains_key(at)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let told = ask(&new);
        self.all.extend(new.into_iter().zip(told));
        write(&self.path, &self.all)
    }
}

/// The answers to the first `each` decisions drawn out of `count` that `fits` lets through. With
/// `--kept` those answered before are not asked again, and they count even where this run asks for
/// fewer.
pub fn answers<T: Serialize + DeserializeOwned>(
    asked: &Asked,
    what: (&str, &str),
    (count, each): (usize, usize),
    fits: impl Fn(usize) -> bool,
    ask: impl Fn(&[usize]) -> Vec<Option<T>>,
) -> Result<Answers<T>, String> {
    let mut kept = Kept::open(asked, what)?;
    let mut places = drawn(count, each, asked.seed);
    places.retain(|at| fits(*at));
    kept.ask(&places, ask)?;
    kept.all.retain(|at, _| *at < count);
    Ok(kept.all)
}
