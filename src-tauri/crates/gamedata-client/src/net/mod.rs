mod address;
mod http;

pub use http::{HttpFetch, HttpOptions};

use crate::Result;

/// Reads one published file. A trait so the tests can stand in for the site.
pub trait Fetch: Sync {
    /// The body of `path` (relative to the base address), never more than `limit` bytes.
    fn fetch(&self, path: &str, limit: u64) -> Result<Vec<u8>>;
}
