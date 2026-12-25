//! A cheap summary of everything a build is made of: when it has not changed there is nothing to
//! build or download.

use std::collections::BTreeMap;

use gamedata_builder::model::{fork_champions, Patch};
use serde::{Deserialize, Serialize};

use crate::files::sha256;
use crate::net::Network;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fingerprint {
    /// Identifies the builder's code: a new one may write other bytes from the same sources.
    pub builder: String,
    pub version: String,
    /// The list of each folder of the patch that is read, and the validator of the fork's file.
    pub sources: BTreeMap<String, String>,
}

/// None when the fork gives no validator: then nothing can be told without building.
pub fn take(network: &dyn Network, builder: &str, patch: &Patch) -> gamedata_builder::Result<Option<Fingerprint>> {
    // The files of the patch are watched through the lists of their folders, which came with the
    // patch: they give the date and size of each file, so no file is asked about on its own. A
    // list is made up on request and has no validator: its content stands for one.
    let mut sources: BTreeMap<String, String> =
        patch.listings.iter().map(|(url, list)| (url.clone(), sha256(list))).collect();
    let url = fork_champions();
    let Some(validator) = network.validator(&url)? else { return Ok(None) };
    sources.insert(url, validator);
    Ok(Some(Fingerprint { builder: builder.to_string(), version: patch.version.clone(), sources }))
}
