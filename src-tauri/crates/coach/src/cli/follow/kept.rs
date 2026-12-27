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

/// The answers to the first `each` decisions drawn out of `count` that `fits` lets through. With
/// `--kept` those answered before are not asked again, and they count even where this run asks for
/// fewer.
pub fn answers<T: Serialize + DeserializeOwned>(
    asked: &Asked,
    (kind, champion): (&str, &str),
    (count, each): (usize, usize),
    fits: impl Fn(usize) -> bool,
    ask: impl Fn(&[usize]) -> Vec<Option<T>>,
) -> Result<Answers<T>, String> {
    let path = folder().join(kind).join(format!("{champion}.json"));
    let mut kept: Answers<T> = if asked.kept && path.exists() {
        read(&path)?
    } else {
        Answers::new()
    };
    let mut new = drawn(count, each, asked.seed);
    new.retain(|at| !kept.contains_key(at) && fits(*at));
    if !new.is_empty() {
        let told = ask(&new);
        kept.extend(new.into_iter().zip(told));
        write(&path, &kept)?;
    }
    kept.retain(|at, _| *at < count);
    Ok(kept)
}
