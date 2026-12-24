//! Recorded answers in a folder.

use std::path::PathBuf;

use super::{recorded_path, Source};
use crate::{Error, Result};

pub struct DirSource {
    folder: PathBuf,
}

impl DirSource {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self { folder: folder.into() }
    }
}

impl Source for DirSource {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let file = recorded_path(&self.folder, url)?;
        std::fs::read(&file).map_err(|e| Error::Source { url: url.to_string(), reason: format!("{}: {e}", file.display()) })
    }
}
