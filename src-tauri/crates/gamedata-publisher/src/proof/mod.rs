//! The proof of the combat sheets: champion by champion and item by item, what a sheet lacks and
//! where, with nobody to look at it.
//!
//! - `base`: one database as the proof reads it, with the fight's view of its sheets
//! - `atoms`: what a sheet carries, hit by hit and effect by effect
//! - `blows`: how many times each key hits, so that losing one hit shows
//! - `pieces`: what only the kind of a champion's piece says, and whose key it is
//! - `champion`, `gear`: what one record lacks on its own
//! - `compare`: what the new database lost or changed against the published one
//! - `claims`: which part of a sheet each promise of the words is held against
//! - `stretches`: the default text of a key, cut where it turns to another form
//! - `aside`: the words a `utility` entry answers for
//! - `wording`: a promise kept in another shape, and one the game took out of the words
//! - `elsewhere`: what another key, form or piece of the same champion answers for
//! - `doubts`: what the reading is unsure of, told and listed when new
//! - `review`: the robot's step, which amends a database before it is written (`write`)
//! - `carry`: what takes its place in a round whose proof did not run
//! - `memory`: what the next run compares with, carried in the sheets
//!
//! A new kind of check goes in `champion` or `gear`, as one more list of findings.

mod aside;
mod atoms;
mod base;
mod blows;
mod carry;
mod champion;
mod claims;
mod compare;
mod delivered;
mod doubts;
mod elsewhere;
mod gear;
mod memory;
mod pieces;
mod record;
mod review;
mod stretches;
mod wording;
mod write;

use serde::Serialize;

pub use base::{Base, Parts, Words};
pub use carry::carry;
pub use champion::champion;
pub use compare::{compare, Compared, Decision, Fate};
pub use doubts::newly_unread;
pub use gear::{item, rune};
pub use pieces::knows_piece;
pub use record::unmoved;
pub use review::{review, Previous, Reviewed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Code {
    /// Nothing in the sheet speaks of it and nothing says why.
    Vanished,
    /// The words promise something the sheet has no trace of.
    Missing,
    /// The sheet has it, only behind a condition the fight does not count.
    Uncounted,
    /// The fight leaves it out, and says why.
    LeftOut,
    /// The reading of the game's files gave up on it, and says why.
    Unread,
    /// The published sheet counted it and this one does not.
    Lost,
    /// The game's record is the same and the sheet is not.
    Changed,
    /// Read by approximation, as the sheet itself says.
    Review,
}

/// One thing a sheet lacks.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding {
    pub code: Code,
    /// The key ("Q", "P") or the name of the effect.
    pub at: String,
    pub what: String,
    /// Sure enough for the robot to act on; a doubt is only told to whoever asks.
    pub sure: bool,
}

impl Finding {
    pub fn new(code: Code, at: impl Into<String>, what: impl Into<String>) -> Self {
        Self { code, at: at.into(), what: what.into(), sure: true }
    }

    pub fn weighed(self, sure: bool) -> Self {
        Self { sure, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Champion,
    Item,
    Rune,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Champion, Kind::Item, Kind::Rune];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Champion => "champion",
            Kind::Item => "item",
            Kind::Rune => "rune",
        }
    }
}

/// What the proof says of one record, as it is answered in JSON.
#[derive(Clone, Debug, Serialize)]
pub struct Answer {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub findings: Vec<Finding>,
}

/// The findings of one record; empty when the database has no such record.
pub fn prove(base: &Base, kind: Kind, id: &str) -> Vec<Finding> {
    match kind {
        Kind::Champion => champion(base, id),
        Kind::Item => id.parse().map(|id| item(base, id)).unwrap_or_default(),
        Kind::Rune => id.parse().map(|id| rune(base, id)).unwrap_or_default(),
    }
}

/// One record with its findings, `id` in any case; None when the database has no such record.
pub fn answer(base: &Base, kind: Kind, id: &str) -> Option<Answer> {
    let (id, name) = base.ids(kind).into_iter().find(|(known, _)| known.eq_ignore_ascii_case(id))?;
    Some(Answer { kind, findings: prove(base, kind, &id), id, name })
}

/// Every record of one kind, each as it would be answered.
pub fn all(base: &Base, kind: Kind) -> Vec<Answer> {
    base.ids(kind).into_iter().map(|(id, name)| Answer { kind, findings: prove(base, kind, &id), id, name }).collect()
}
