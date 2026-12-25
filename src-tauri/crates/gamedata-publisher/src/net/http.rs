//! The real sources.

use std::time::Duration;

use gamedata_builder::source::{HttpSource, Recording, Source};
use gamedata_builder::{Error, Result};
use reqwest::blocking::Client;
use reqwest::header::{HeaderName, ETAG, LAST_MODIFIED};

use super::Network;

const TIMEOUT: Duration = Duration::from_secs(30);

pub struct HttpNetwork {
    source: Box<dyn Source>,
    client: Client,
}

impl HttpNetwork {
    /// `record` keeps a copy of everything fetched, to be read again with `RecordedNetwork`.
    pub fn new(record: Option<&std::path::Path>) -> Result<Self> {
        let mut source: Box<dyn Source> = Box::new(HttpSource::new()?);
        if let Some(folder) = record {
            source = Box::new(Recording::new(source, folder));
        }
        // Validators of the files as they are: a server may tag a compressed answer differently
        // each time, and the fingerprint would change by itself. The builder's gzip turns it on for
        // every client of a build, so it is turned off here.
        let client = Client::builder().use_rustls_tls().no_gzip().user_agent("gamedata-publisher").timeout(TIMEOUT).build()?;
        Ok(Self { source, client })
    }
}

impl Source for HttpNetwork {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.source.get(url)
    }
}

impl Network for HttpNetwork {
    fn validator(&self, url: &str) -> Result<Option<String>> {
        let failed = |reason: String| Error::Source { url: url.to_string(), reason };
        let answer = self.client.head(url).send().map_err(|e| failed(e.to_string()))?;
        if !answer.status().is_success() {
            return Err(failed(format!("HTTP {}", answer.status().as_u16())));
        }
        let header = |name: HeaderName| answer.headers().get(name).and_then(|value| value.to_str().ok());
        // A compressing edge may mark the same ETag as weak.
        let etag = header(ETAG).map(|tag| tag.trim_start_matches("W/"));
        Ok(etag.or_else(|| header(LAST_MODIFIED)).map(str::to_string))
    }
}
