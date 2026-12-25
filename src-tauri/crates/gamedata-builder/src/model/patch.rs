//! Which patch is current, and a stamp that changes with anything in its folders.
//!
//! `latest` says the patch; every file is then read from the numbered folder of that patch, which
//! must already list. The lists give the date and size of every file, so they also tell when one
//! was corrected in the middle of a patch: an export writes the champion records before the
//! strings and the client files, so those lists change after the records do.

use gamedata::DATA_LOCALES;
use serde::Deserialize;

use super::{json, urls};
use crate::source::{get_all, Source, CDRAGON};
use crate::{Error, Result};

/// Lists asked for at a time.
const AT_ONCE: usize = 4;

pub struct Patch {
    /// The folder, such as "16.24".
    pub number: String,
    /// The version the database carries, such as "16.24.1".
    pub version: String,
    /// Changes when a watched folder does.
    pub stamp: String,
    /// Every watched list, by its URL.
    pub listings: Vec<(String, Vec<u8>)>,
}

#[derive(Deserialize)]
struct Content {
    /// Such as "16.24.8469498+branch.releases-16-24.content.release".
    version: String,
}

pub fn latest_url() -> String {
    format!("{CDRAGON}/latest/content-metadata.json")
}

fn number_of(version: &str) -> Option<String> {
    let number = |part: &&str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let mut parts = version.split('.');
    let major = parts.next().filter(number)?;
    let minor = parts.next().filter(number)?;
    Some(format!("{major}.{minor}"))
}

// FNV-1a: it only has to differ when the lists do.
fn stamp_of(listings: &[(String, Vec<u8>)]) -> String {
    let bytes = listings.iter().flat_map(|(url, list)| url.as_bytes().iter().chain(list));
    let hash =
        bytes.fold(0xcbf2_9ce4_8422_2325_u64, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3));
    format!("{hash:016x}")
}

pub fn current_patch(source: &dyn Source) -> Result<Patch> {
    let url = latest_url();
    let content: Content = json(source, &url)?;
    let Some(number) = number_of(&content.version) else {
        return Err(Error::Shape { url, reason: format!("\"{}\" is not a patch number", content.version) });
    };
    let locales = DATA_LOCALES.iter().map(|&(_, locale)| locale);
    let addresses: Vec<String> =
        urls::watched_folders(locales).iter().map(|folder| urls::listing(&number, folder)).collect();
    let answers = get_all(source, &addresses, AT_ONCE)?;
    let listings: Vec<(String, Vec<u8>)> = addresses.into_iter().zip(answers).collect();
    let (version, stamp) = (format!("{number}.1"), stamp_of(&listings));
    Ok(Patch { number, version, stamp, listings })
}
