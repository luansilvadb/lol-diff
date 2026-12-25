//! The files of a numbered patch folder are cached for a year, so one corrected in the middle of
//! the patch can stay out of date for weeks under its plain address. A query that changes with
//! the content of the folder gets the file as it is now.

use super::{Source, CDRAGON};
use crate::{Error, Result};

pub(crate) struct Stamped<'a> {
    inner: &'a dyn Source,
    folder: String,
    stamp: &'a str,
}

impl<'a> Stamped<'a> {
    /// Stamps what lies in the folder of patch `number`; other addresses pass unchanged.
    pub(crate) fn new(inner: &'a dyn Source, number: &str, stamp: &'a str) -> Self {
        Self { inner, folder: format!("{CDRAGON}/{number}/"), stamp }
    }
}

impl Source for Stamped<'_> {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        if !url.starts_with(&self.folder) {
            return self.inner.get(url);
        }
        // Errors name the plain address: it is what stays the same from one run to the next.
        self.inner.get(&format!("{url}?v={}", self.stamp)).map_err(|error| match error {
            Error::Source { reason, .. } => Error::Source { url: url.to_string(), reason },
            other => other,
        })
    }
}
