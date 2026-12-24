//! The network as a build sees it: the version already chosen, and an icon published before under
//! the same URL read from the site instead of downloaded.

use std::sync::atomic::{AtomicUsize, Ordering};

use gamedata_builder::model::versions_url;
use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};

use crate::files::sha256;
use crate::net::Network;
use crate::site::Site;
use crate::state::{stored_icon, IconCache};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Champion, item and spell icons carry the patch in their URL; rune icons do not, so they are
/// fetched again when the patch changes.
pub fn cache_key(url: &str, version: &str) -> String {
    if url.contains(&format!("/cdn/{version}/")) {
        url.to_string()
    } else {
        format!("{url}#{version}")
    }
}

pub struct ReusingSource<'a> {
    network: &'a dyn Network,
    site: &'a Site,
    cache: &'a IconCache,
    version: &'a str,
    downloaded: AtomicUsize,
    reused: AtomicUsize,
}

impl<'a> ReusingSource<'a> {
    pub fn new(network: &'a dyn Network, site: &'a Site, cache: &'a IconCache, version: &'a str) -> Self {
        Self { network, site, cache, version, downloaded: AtomicUsize::new(0), reused: AtomicUsize::new(0) }
    }

    /// Icons downloaded and icons taken from the site.
    pub fn counts(&self) -> (usize, usize) {
        (self.downloaded.load(Ordering::SeqCst), self.reused.load(Ordering::SeqCst))
    }

    fn stored(&self, url: &str) -> Option<Vec<u8>> {
        let hash = self.cache.get(&cache_key(url, self.version))?;
        let bytes = std::fs::read(self.site.blob(&stored_icon(hash))).ok()?;
        (sha256(&bytes) == hash).then_some(bytes)
    }
}

impl Source for ReusingSource<'_> {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        // The version the run started with, even if a newer one appears meanwhile.
        if url == versions_url() {
            return Ok(serde_json::to_vec(&[self.version])?);
        }
        if !url.ends_with(".png") {
            return self.network.get(url);
        }
        if let Some(bytes) = self.stored(url) {
            self.reused.fetch_add(1, Ordering::SeqCst);
            return Ok(bytes);
        }
        let bytes = self.network.get(url)?;
        // An error page or an empty answer counts as a failed download, to be tried again.
        if !bytes.starts_with(PNG) {
            return Err(Error::Source { url: url.to_string(), reason: "not a PNG image".into() });
        }
        self.downloaded.fetch_add(1, Ordering::SeqCst);
        Ok(bytes)
    }
}
