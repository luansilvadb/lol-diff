//! What the purchase planner has to be told about the match besides the fights.

mod candidates;
mod situation;
mod starter;
mod stats;

pub(crate) use candidates::{candidates, Cut};
pub(crate) use situation::{situation, usual_towers};
pub(crate) use starter::starter;
pub(crate) use stats::{stats, total};
