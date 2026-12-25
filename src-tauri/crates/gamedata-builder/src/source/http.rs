//! The sources on the network.

use std::time::Duration;

use reqwest::blocking::Client;

use super::Source;
use crate::{Error, Result};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// For a whole answer; the largest source (the fork's champions) is about 14 MB.
const TIMEOUT: Duration = Duration::from_secs(120);

pub struct HttpSource {
    client: Client,
}

impl HttpSource {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            // Said explicitly: a workspace build also turns on the app's native TLS.
            .use_rustls_tls()
            .gzip(true)
            .user_agent("gamedata-builder")
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(TIMEOUT)
            .build()?;
        Ok(Self { client })
    }
}

// reqwest says only "error sending request"; the cause is what tells a timeout from a bad name.
fn reason(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(next) = cause {
        text.push_str(&format!(": {next}"));
        cause = next.source();
    }
    text
}

impl Source for HttpSource {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let failed = |reason: String| Error::Source { url: url.to_string(), reason };
        let answer = self.client.get(url).send().map_err(|e| failed(reason(&e)))?;
        if !answer.status().is_success() {
            return Err(failed(format!("HTTP {}", answer.status().as_u16())));
        }
        Ok(answer.bytes().map_err(|e| failed(reason(&e)))?.to_vec())
    }
}
