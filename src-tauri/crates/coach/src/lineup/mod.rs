//! Which ten champions are fighting: the real ones, and a few typical ones where nobody knows.

mod party;
mod scenarios;

pub(crate) use party::{Lineup, Party};
pub(crate) use scenarios::{draws, LINEUPS};
