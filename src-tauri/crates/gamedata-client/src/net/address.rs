//! Which addresses may be asked for the database.

use reqwest::Url;

use crate::{Error, Result};

/// Only https, except this same machine (tests and a site served locally).
pub fn base_url(text: &str) -> Result<Url> {
    let refused = |why: &str| Error::Refused(format!("{text}: {why}"));
    let mut url = Url::parse(text).map_err(|error| refused(&error.to_string()))?;
    let local = matches!(url.host_str(), Some("127.0.0.1" | "localhost"));
    match url.scheme() {
        "https" => {}
        "http" if local => {}
        _ => return Err(refused("only https is allowed")),
    }
    // Without the slash, `join` would drop the last folder of the address.
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}

/// A redirect may move a file inside the site, not hand the request to somebody else.
pub fn same_site(from: &Url, to: &Url) -> bool {
    from.scheme() == to.scheme() && from.host_str() == to.host_str() && from.port_or_known_default() == to.port_or_known_default()
}
