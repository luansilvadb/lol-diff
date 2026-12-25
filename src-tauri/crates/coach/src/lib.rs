//! The judge of LoL Diff: how many seconds of fighting a set of items is worth in this match.
//!
//! A second is what `combat` means by it: a twentieth of a death the other side suffers over mine.
//!
//! It brings the other crates together: `fighters` turns everyone on the field into numbers,
//! `combat` runs the fights, `advisor` plans the purchases. Here is what lies between them: who
//! is in each fight, what is assumed of whoever is unknown, and what everyone else will hold
//! later on.
//!
//! The app calls [`advise_match`] with a [`Match`] and a [`Typical`] table, which [`generate`]
//! makes for every patch.

mod advise;
mod answer;
mod book;
pub mod clashes;
mod draw;
mod effort;
pub mod facts;
mod future;
mod judge;
mod known;
mod lineup;
mod parallel;
mod perks;
mod reasons;
mod signals;
mod skills;
pub mod tune;
mod typical;
mod why;
mod worth;

pub use advise::{advise_match, advise_with};
pub use advisor::economy::income::gold_at as usual_gold;
pub use advisor::{Config, Lane};
pub use answer::{Answer, Matchup, Reasons};
pub use effort::Effort;
pub use known::{main_lane, Item, Match, Seat};
pub use perks::{advise_perks, advise_perks_with, settle_perks, Page, PerkAdvice};
pub use reasons::{appraise_match, explain_match};
pub use skills::{advise_skills, advise_skills_with, SkillAdvice};
pub use typical::{generate, Build, Extra, Progress, Tied, Typical, ROUNDS};
pub use why::{why, Why};
pub use worth::{worth, StatWorth, Worth};
