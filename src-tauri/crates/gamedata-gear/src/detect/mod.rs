//! What looks wrong in a finished sheet: nothing here changes a sheet, it only points.

mod client;
mod plausible;
mod unread;

pub use unread::{unread, unused};

use std::collections::BTreeSet;

use gamedata::gear::{ItemSheet, Piece};

use crate::record::Record;
use crate::sources::Sources;
use crate::text::Block;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub subject: String,
    pub what: String,
}

impl Finding {
    pub fn new(subject: &str, what: impl Into<String>) -> Self {
        Self { subject: subject.to_string(), what: what.into() }
    }
}

/// The checks for what has no client stats to compare with: runes, shards and spells.
pub fn loose(subject: &str, text: &str, record: &Record, used: &BTreeSet<String>, pieces: &[Piece]) -> Vec<Finding> {
    let block = [Block { name: subject.to_string(), active: false, body: text.to_string() }];
    let mut found = unread(subject, &block, record, used);
    found.extend(plausible::pieces(subject, pieces));
    found.extend(unused(subject, None, record, used));
    found
}

// Headings that only announce another effect, which carries the piece.
// "Activate" is filed under the name of the active it spells out.
const ANNOUNCING: [&str; 7] =
    ["Energized", "Galvanize", "Stormraider", "ACTIVE", "Activate", "Shared Riches", "Goliath"];

fn named<'a>(pieces: &'a [Piece], name: &str) -> Option<&'a Piece> {
    pieces.iter().find(|piece| piece.name == name)
}

/// The effects the text names that left nothing in the sheet.
pub fn silent(subject: &str, blocks: &[Block], covered: &[&str]) -> Vec<Finding> {
    let known = |name: &str| covered.contains(&name) || ANNOUNCING.contains(&name);
    let lost = blocks.iter().filter(|block| !known(&block.name));
    lost.map(|block| Finding::new(subject, format!("the effect {} left no piece", block.name))).collect()
}

pub fn item(
    sources: &Sources,
    sheet: &ItemSheet,
    record: &Record,
    used: &BTreeSet<String>,
    blocks: &[Block],
) -> Vec<Finding> {
    let mut covered: Vec<&str> = sheet.pieces.iter().map(|p| p.name.as_str()).collect();
    covered.extend(sheet.growth.iter().map(|g| g.name.as_str()));
    covered.extend(sheet.utility.iter().map(|u| u.name.as_str()));
    covered.extend(sheet.unresolved.iter().map(|u| u.what.as_str()));
    covered.retain(|name| !name.is_empty());
    let name = sheet.name.as_str();
    let mut found = silent(name, blocks, &covered);
    found.extend(unread(name, blocks, record, used));
    found.extend(plausible::pieces(name, &sheet.pieces));
    found.extend(client::stats(sources, sheet));
    found.extend(client::headings(sources, sheet, blocks));
    if named(&sheet.pieces, name).is_none() {
        found.extend(unused(name, Some(&sheet.stats), record, used));
    }
    found
}
