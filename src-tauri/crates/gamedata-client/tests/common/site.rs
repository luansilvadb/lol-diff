//! A published site held in memory, that can be made to fail.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use gamedata::cdn::{file_path, index_path, manifest_path, Index, Manifest};
use gamedata_client::{Error, Fetch, Result};

use super::{entry, manifest, Files};

#[derive(Default)]
pub struct FakeSite {
    files: Mutex<HashMap<String, Vec<u8>>>,
    asked: Mutex<Vec<String>>,
    /// From this request on (counting from 1) the network is down.
    pub fail_from: AtomicUsize,
    /// At this request the process dies.
    pub die_at: AtomicUsize,
    /// Each answer takes this long, to see how many are asked at once.
    pub slow_ms: AtomicUsize,
    running: AtomicUsize,
    pub most_at_once: AtomicUsize,
}

impl FakeSite {
    pub fn with(release: u32, patch: &str, files: &Files) -> Self {
        let site = Self::default();
        site.publish(release, patch, files);
        site
    }

    pub fn publish(&self, release: u32, patch: &str, files: &Files) {
        for (path, content) in files {
            self.put(&file_path(&entry(path, content)), content);
        }
        self.publish_manifest(&manifest(release, patch, files));
    }

    /// Makes `manifest` the current release, whatever it names.
    pub fn publish_manifest(&self, manifest: &Manifest) {
        self.put(&manifest_path(manifest.release), &serde_json::to_vec(manifest).unwrap());
        let index = Index {
            format: manifest.format,
            release: manifest.release,
            patch: manifest.patch.clone(),
            published_at: manifest.published_at.clone(),
            checked_at: manifest.published_at.clone(),
            held: None,
        };
        self.put(&index_path(), &serde_json::to_vec(&index).unwrap());
    }

    pub fn put(&self, path: &str, content: &[u8]) {
        self.files.lock().unwrap().insert(path.to_string(), content.to_vec());
    }

    /// The paths asked for, and forgets them.
    pub fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
}

impl Fetch for FakeSite {
    fn fetch(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        let number = {
            let mut asked = self.asked.lock().unwrap();
            asked.push(path.to_string());
            asked.len()
        };
        let failed = |reason: &str, offline| Error::Download { url: path.to_string(), reason: reason.to_string(), offline };
        assert!(number != self.die_at.load(Ordering::SeqCst), "the process dies here");
        let fail_from = self.fail_from.load(Ordering::SeqCst);
        if fail_from != 0 && number >= fail_from {
            return Err(failed("no network", true));
        }
        let at_once = self.running.fetch_add(1, Ordering::SeqCst) + 1;
        self.most_at_once.fetch_max(at_once, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(self.slow_ms.load(Ordering::SeqCst) as u64));
        self.running.fetch_sub(1, Ordering::SeqCst);
        let body = self.files.lock().unwrap().get(path).cloned().ok_or_else(|| failed("HTTP 404", false))?;
        if body.len() as u64 > limit {
            return Err(Error::TooLarge { what: path.to_string(), limit });
        }
        Ok(body)
    }
}
