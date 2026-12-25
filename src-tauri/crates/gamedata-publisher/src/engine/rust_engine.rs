//! The engine of the app over database folders, in this process.

use std::path::Path;

use ::engine::Db;

use super::{check_engine, guarded, Engine, EngineFailure, EngineReport};
use crate::{Error, Result};

pub struct RustEngine;

// A file missing or broken counts as empty, as the app reads them.
fn load(folder: &Path) -> std::result::Result<Db, String> {
    guarded(|| Ok::<_, String>(Db::read(|file| std::fs::read_to_string(folder.join(file)).ok())))
}

impl Engine for RustEngine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> Result<EngineReport> {
        // The published one passed when it went out: that it cannot be loaded now says nothing
        // about the candidate.
        let before = published.map(load).transpose().map_err(Error::Engine)?;
        Ok(match load(candidate) {
            Ok(db) => check_engine(&db, before.as_ref()),
            Err(reason) => {
                let failures = vec![EngineFailure { reason, ..EngineFailure::default() }];
                EngineReport { failures, ..EngineReport::default() }
            }
        })
    }
}
