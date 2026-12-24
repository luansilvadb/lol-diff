//! Keeps a copy of every answer of another source, readable again with `DirSource`.

use std::path::PathBuf;

use super::{recorded_path, Source};
use crate::{output::write_file, Result};

pub struct Recording {
    inner: Box<dyn Source>,
    folder: PathBuf,
}

impl Recording {
    pub fn new(inner: Box<dyn Source>, folder: impl Into<PathBuf>) -> Self {
        Self { inner, folder: folder.into() }
    }
}

impl Source for Recording {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let bytes = self.inner.get(url)?;
        write_file(&recorded_path(&self.folder, url)?, &bytes)?;
        Ok(bytes)
    }
}
