//! The judge of LoL Diff: how many seconds of fighting a set of items is worth in this match.
//!
//! A second is what `combat` means by it: a twentieth of a death the other side suffers over mine.
//!
//! It brings the other crates together: `fighters` turns everyone on the field into numbers,
//! `combat` runs the fights, `advisor` plans the purchases. Here is what lies between them: who
//! is in each fight, what is assumed of whoever is unknown, and what everyone else will hold
//! later on.
//!
//! The app calls [`try_advise`] with a [`Match`] and a [`Typical`] table, which [`generate`]
//! makes for every patch.

// A panic takes the whole app down with it. What is only for development may still have one.
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

mod advise;
mod answer;
mod book;
#[allow(clippy::indexing_slicing)]
pub mod clashes;
pub mod counters;
#[allow(clippy::indexing_slicing)]
pub mod draft;
mod draw;
mod effort;
#[allow(clippy::indexing_slicing)]
pub mod facts;
#[allow(clippy::indexing_slicing)]
pub mod follow;
// Only the list itself goes to the app, which works none out.
#[allow(clippy::indexing_slicing)]
pub mod force;
mod future;
mod judge;
mod known;
mod lineup;
#[allow(clippy::indexing_slicing)]
pub mod matches;
mod parallel;
mod perks;
mod problem;
pub mod progress;
mod reasons;
mod signals;
mod skills;
pub mod tested;
#[allow(clippy::indexing_slicing)]
pub mod tune;
mod typical;
mod why;
mod worth;

pub use advise::{advise_with, try_advise};
pub use advisor::economy::income::gold_at as usual_gold;
pub use advisor::{Config, Lane};
pub use answer::{Answer, Matchup, Reasons};
pub use effort::{Effort, Stop};
pub use judge::Refusal;
pub use known::{main_lane, waits_for_boots, Item, Match, Seat};
pub use perks::{
    advise_perks_with, perks_behind, settle_perks, try_advise_perks, Page, PerkAdvice,
};
pub use problem::Problem;
pub use reasons::{appraise_match, explain_match};
pub use skills::{advise_skills_with, skills_behind, try_advise_skills, SkillAdvice};
pub use typical::{
    generate, generate_from, Build, Change, Extra, Made, Making, Progress, Tied, Typical, ROUNDS,
};
pub use why::{gains, is_long, why, why_all, why_beside, ByScene, Gain, Of, Why};
pub use worth::{worth, StatWorth, Worth};
