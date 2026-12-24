//! What tells one warning from another: the code of a reason and what it is about (which
//! champion or item and which field, which source file), never the values, which move while the
//! problem stays the same.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::limits::MAX_SUBJECTS;

/// Stands for every subject of a code.
pub const ALL: &str = "*";
/// Subjects quote downloaded names.
const SUBJECT_LENGTH: usize = 160;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Problems(BTreeMap<String, BTreeSet<String>>);

impl Problems {
    pub fn add(&mut self, code: &str, subject: &str) {
        let subjects = self.0.entry(code.to_string()).or_default();
        if subjects.contains(ALL) {
            return;
        }
        subjects.insert(subject.chars().take(SUBJECT_LENGTH).collect());
        // Too many to tell apart: one problem from here on, or the state would grow with each.
        if subject == ALL || subjects.len() > MAX_SUBJECTS {
            *subjects = BTreeSet::from([ALL.to_string()]);
        }
    }

    pub fn merge(&mut self, other: &Problems) {
        for (code, subject) in other.iter() {
            self.add(code, subject);
        }
    }

    pub fn covers(&self, code: &str, subject: &str) -> bool {
        self.0.get(code).is_some_and(|subjects| subjects.contains(ALL) || subjects.contains(subject))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().flat_map(|(code, subjects)| subjects.iter().map(move |subject| (code.as_str(), subject.as_str())))
    }
}

/// A message or address without its numbers: a line, a count or a patch in it moves while the
/// fault stays.
pub fn without_numbers(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out
}
