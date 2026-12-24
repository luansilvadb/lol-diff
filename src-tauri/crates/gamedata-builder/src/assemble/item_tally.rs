//! How many shop items the game's files fail, and what each failure is worth: a warning for one
//! item, an error when they are so many that the files are not what they should be.

use std::collections::BTreeSet;

use crate::text::Unsolved;
use crate::{Error, Result};

/// Share of the shop's items that may lack their record or text, or use a formula this code does
/// not know. An odd item is a handful at most; more than one in twenty is not an oddity.
const MAX_SHARE: f64 = 0.05;

#[derive(Default)]
pub(super) struct Tally {
    missing: Vec<String>,
    /// Items with a formula of a type this code does not know.
    unknown: BTreeSet<String>,
    warnings: Vec<String>,
}

impl Tally {
    pub fn missing(&mut self, item: &str) {
        self.missing.push(item.to_string());
        self.warnings.push(format!("item {item}: the game's files have no record or no text of it"));
    }

    /// `what` of the item was left out for these reasons; only the first is written.
    pub fn unsolved(&mut self, item: &str, what: &str, reasons: &[Unsolved]) {
        let Some(first) = reasons.first() else { return };
        if reasons.iter().any(|reason| matches!(reason, Unsolved::UnknownType(_))) {
            self.unknown.insert(item.to_string());
        }
        self.warnings.push(format!("item {item}: {what} incomplete: {first}"));
    }

    /// The warnings, unless too many of the `items` of the shop failed. `url` names the files.
    pub fn finish(self, url: &str, items: usize) -> Result<Vec<String>> {
        let many = |count: usize| count as f64 > items as f64 * MAX_SHARE;
        if many(self.missing.len()) {
            let such = self.missing.first().map_or("", String::as_str);
            let reason = format!("{} of {items} items have no record or text yet, such as {such}", self.missing.len());
            return Err(Error::Source { url: url.to_string(), reason });
        }
        if many(self.unknown.len()) {
            let such = self.unknown.first().map_or("", String::as_str);
            let reason = format!("{} of {items} items use unknown formulas, such as {such}", self.unknown.len());
            return Err(Error::Shape { url: url.to_string(), reason });
        }
        Ok(self.warnings)
    }
}
