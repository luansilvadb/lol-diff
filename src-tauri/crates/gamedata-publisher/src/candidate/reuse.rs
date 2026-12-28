//! The network as a build sees it: the patch already chosen, with its lists as the fingerprint saw
//! them, and an icon published before from the same address read from the site.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use gamedata_builder::model::{latest_url, Patch};
use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};

use crate::files::sha256;
use crate::net::Network;
use crate::site::Site;
use crate::state::{stored_icon, IconCache};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

// The query only tells caches apart.
fn plain(url: &str) -> &str {
    url.split_once('?').map_or(url, |(address, _)| address)
}

/// The address of an icon carries its patch; the stamp tells apart what is corrected within one.
pub fn cache_key(url: &str, stamp: &str) -> String {
    format!("{}#{stamp}", plain(url))
}

pub struct ReusingSource<'a> {
    network: &'a dyn Network,
    site: &'a Site,
    cache: &'a IconCache,
    patch: &'a Patch,
    downloaded: AtomicUsize,
    reused: AtomicUsize,
    asked: Mutex<Vec<String>>,
}

impl<'a> ReusingSource<'a> {
    pub fn new(network: &'a dyn Network, site: &'a Site, cache: &'a IconCache, patch: &'a Patch) -> Self {
        let (downloaded, reused, asked) = Default::default();
        Self { network, site, cache, patch, downloaded, reused, asked }
    }

    /// Icons downloaded and icons taken from the site.
    pub fn counts(&self) -> (usize, usize) {
        (self.downloaded.load(Ordering::SeqCst), self.reused.load(Ordering::SeqCst))
    }

    /// The source files asked for, in the order the build did; icons are left out.
    pub fn into_asked(self) -> Vec<String> {
        self.asked.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    fn stored(&self, url: &str) -> Option<Vec<u8>> {
        let hash = self.cache.get(&cache_key(url, &self.patch.stamp))?;
        let icon = stored_icon(hash);
        // In the first build of a format the icon is only in the folder of the one before.
        let own = std::fs::read(self.site.blob(&icon));
        let bytes = own.or_else(|_| std::fs::read(self.site.former().blob(&icon))).ok()?;
        (sha256(&bytes) == hash).then_some(bytes)
    }

    fn file(&self, url: &str) -> Result<Vec<u8>> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner).push(plain(url).to_string());
        match self.patch.listings.iter().find(|(listed, _)| listed == url) {
            Some((_, list)) => Ok(list.clone()),
            None => self.network.get(url),
        }
    }
}

impl Source for ReusingSource<'_> {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        // The patch the run started with, even if a newer one appears meanwhile.
        if url == latest_url() {
            return Ok(serde_json::to_vec(&serde_json::json!({ "version": self.patch.version }))?);
        }
        if !plain(url).ends_with(".png") {
            return self.file(url);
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
