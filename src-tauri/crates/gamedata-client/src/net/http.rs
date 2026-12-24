//! The real site, over HTTP with rustls and gzip.

use std::error::Error as _;
use std::io::Read;
use std::thread;
use std::time::Duration;

use reqwest::blocking::{Client, ClientBuilder};
use reqwest::{redirect, Url};

use super::address::{base_url, same_site};
use super::Fetch;
use crate::{Error, Result};

#[derive(Clone, Copy, Debug)]
pub struct HttpOptions {
    /// For one request, from connecting to the last byte: a server that drips bytes is cut off.
    pub timeout: Duration,
    pub connect_timeout: Duration,
    pub attempts: u32,
    /// Before the second attempt; each later one waits this much longer.
    pub retry_wait: Duration,
}

impl Default for HttpOptions {
    fn default() -> Self {
        let seconds = Duration::from_secs;
        Self { timeout: seconds(60), connect_timeout: seconds(10), attempts: 3, retry_wait: Duration::from_millis(500) }
    }
}

pub struct HttpFetch {
    client: Client,
    base: Url,
    options: HttpOptions,
}

struct Failure {
    error: Error,
    transient: bool,
}

/// reqwest's own message leaves the cause out, and repeats the address.
fn describe(error: reqwest::Error) -> String {
    let error = error.without_url();
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(next) = cause {
        text = format!("{text}: {next}");
        cause = next.source();
    }
    text
}

fn client_builder(connect_timeout: Duration) -> ClientBuilder {
    let inside = redirect::Policy::custom(|attempt| match attempt.previous().first() {
        Some(first) if same_site(first, attempt.url()) && attempt.previous().len() <= 5 => attempt.follow(),
        _ => attempt.error("redirect refused: another site, or too many"),
    });
    // Explicit: inside the app native TLS is linked too, and would be reqwest's default.
    let builder = Client::builder().use_rustls_tls().gzip(true).redirect(inside);
    builder.user_agent("gamedata-client").connect_timeout(connect_timeout)
}

impl HttpFetch {
    pub fn new(base: &str) -> Result<Self> {
        Self::with_options(base, HttpOptions::default())
    }

    pub fn with_options(base: &str, options: HttpOptions) -> Result<Self> {
        let base = base_url(base)?;
        // A system store with no usable certificate at all must not stop the built-in ones.
        let client = client_builder(options.connect_timeout)
            .build()
            .or_else(|_| client_builder(options.connect_timeout).tls_built_in_native_certs(false).build())
            .map_err(|error| Error::Refused(describe(error)))?;
        Ok(Self { client, base, options })
    }

    fn attempt(&self, url: &Url, limit: u64) -> std::result::Result<Vec<u8>, Failure> {
        let failed = |transient, offline, reason| Failure { transient, error: Error::Download { url: url.to_string(), reason, offline } };
        // The timeout of the request covers the body too; the client's would restart at every read.
        let request = self.client.get(url.clone()).timeout(self.options.timeout);
        // A refused redirect is an answer: the network works.
        let answer = request.send().map_err(|error| failed(!error.is_redirect(), !error.is_redirect(), describe(error)))?;
        let status = answer.status();
        if !status.is_success() {
            let transient = status.is_server_error() || matches!(status.as_u16(), 408 | 429);
            return Err(failed(transient, false, format!("HTTP {}", status.as_u16())));
        }
        // Content-Length is not trusted (gzip removes it anyway): reading stops past the limit.
        let mut body = Vec::new();
        let read = answer.take(limit.saturating_add(1)).read_to_end(&mut body);
        read.map_err(|error| failed(true, true, error.to_string()))?;
        if body.len() as u64 > limit {
            return Err(Failure { transient: false, error: Error::TooLarge { what: url.to_string(), limit } });
        }
        Ok(body)
    }
}

impl Fetch for HttpFetch {
    fn fetch(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        let url = self.base.join(path).map_err(|error| Error::Refused(format!("{path}: {error}")))?;
        let mut tries = 1;
        loop {
            match self.attempt(&url, limit) {
                Err(failure) if failure.transient && tries < self.options.attempts => {
                    thread::sleep(self.options.retry_wait * tries);
                    tries += 1;
                }
                result => return result.map_err(|failure| failure.error),
            }
        }
    }
}
