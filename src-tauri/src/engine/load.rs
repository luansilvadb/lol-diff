//! Reading the engine's database from the base on screen.

use ::engine::Db;

use crate::database::Shown;
use crate::error::{Error, Result};

/// Only the files the manifest lists are read; a base without champions or items is broken.
pub fn load(shown: &Shown) -> Result<Db> {
    let db = Db::read(|file| {
        let listed = shown.files.iter().any(|path| path == file);
        listed.then(|| std::fs::read_to_string(shown.dir.join(file)).ok()).flatten()
    });
    if db.champions().is_empty() || db.items().is_empty() {
        return Err(Error::NoDatabase("its champions or items cannot be read"));
    }
    Ok(db)
}
