//! A cheap summary of everything a build is made of: when it has not changed there is nothing to
//! build or download.

use std::collections::BTreeMap;

use gamedata_builder::model::{champion_listing_url, source_urls};
use serde::{Deserialize, Serialize};

use crate::files::sha256;
use crate::net::Network;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fingerprint {
    /// Identifies the builder's code: a new one may write other bytes from the same sources.
    pub builder: String,
    pub version: String,
    /// The validator of each source file.
    pub sources: BTreeMap<String, String>,
}

/// None when a source gives no validator: then nothing can be told without building.
pub fn take(network: &dyn Network, builder: &str, version: &str) -> gamedata_builder::Result<Option<Fingerprint>> {
    let mut sources = BTreeMap::new();
    // The game's champion files are watched through their folder's listing, which gives the date
    // and size of each: one request instead of one per champion. It is made up on request and has
    // no validator, so its content stands for one. It also says first, and alone, that the folder
    // of a new patch is not there yet.
    let listing = champion_listing_url(version)?;
    let listed = sha256(&network.get(&listing)?);
    sources.insert(listing, listed);
    for url in source_urls(version)? {
        let Some(validator) = network.validator(&url)? else { return Ok(None) };
        sources.insert(url, validator);
    }
    Ok(Some(Fingerprint { builder: builder.to_string(), version: version.to_string(), sources }))
}
