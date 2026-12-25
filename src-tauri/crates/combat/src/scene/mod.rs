//! The three situations a purchase is judged in.

mod blend;
mod formation;

pub(crate) use blend::read;
pub(crate) use formation::{close_call, opening, rhythm, stretch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// Lane, 1 against 1 or 2 against 2: short trades that sometimes go to the end.
    Lane,
    /// An enemy finds my player and moves first. My side reacts late.
    Encounter,
    /// Team fight, up to 5 against 5.
    TeamFight,
}
