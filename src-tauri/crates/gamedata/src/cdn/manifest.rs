//! manifests/<release>.json: the files of one release.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::{check_path, ContractError};
use crate::SCHEMA;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileEntry {
    /// Where the file goes in a database folder, with `/` separators.
    pub path: String,
    /// Lowercase hexadecimal.
    pub sha256: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub format: u32,
    pub release: u32,
    pub patch: String,
    pub published_at: String,
    pub files: Vec<FileEntry>,
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Manifest {
    /// To be called on a downloaded manifest before anything it names is written to disk or
    /// requested: the paths stay inside the database folder and the hashes can go into a URL.
    pub fn check(&self) -> Result<(), ContractError> {
        self.check_as(SCHEMA)
    }

    /// `check` for a manifest that has to be of `format`: the robot reads the one before its own.
    pub fn check_as(&self, format: u32) -> Result<(), ContractError> {
        if self.format != format {
            return Err(ContractError::Format(self.format));
        }
        let mut seen = HashSet::new();
        for file in &self.files {
            check_path(&file.path)?;
            if !is_sha256(&file.sha256) {
                return Err(ContractError::Hash(file.sha256.clone()));
            }
            // Windows file names ignore case.
            if !seen.insert(file.path.to_lowercase()) {
                return Err(ContractError::Duplicate(file.path.clone()));
            }
        }
        Ok(())
    }
}
