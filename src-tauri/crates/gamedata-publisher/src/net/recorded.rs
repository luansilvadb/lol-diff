//! Recorded answers in a folder, for running the whole robot without the network.

use std::path::PathBuf;

use gamedata_builder::source::{DirSource, Source};
use gamedata_builder::Result;

use super::Network;
use crate::files::sha256;

pub struct RecordedNetwork(DirSource);

impl RecordedNetwork {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self(DirSource::new(folder))
    }
}

impl Source for RecordedNetwork {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.0.get(url)
    }
}

impl Network for RecordedNetwork {
    // The content stands in for an ETag: editing a recorded file is a changed source.
    fn validator(&self, url: &str) -> Result<Option<String>> {
        Ok(Some(sha256(&self.get(url)?)))
    }
}
