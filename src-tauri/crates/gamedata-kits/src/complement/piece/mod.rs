//! The pieces a complement is made of: one enum, whose variants are written by subject, one file
//! each. They name values of the game's records, never numbers of their own, except counts the
//! tooltip writes in words. The files hold no imports: the names they use are those imported here.

mod counts;
mod growth;
mod keys;
mod life;
mod strikes;

pub use super::fix::Fix;
pub use super::goes::Goes;
pub use super::values::{At, Gain, Name, Num, Take};
use counts::counts;
use growth::growth;
use keys::keys;
use life::life;
use strikes::strikes;

use gamedata::kit::{BoostStat, ControlKind, HitKind, Slot, Stat, StateKind, Trigger};

macro_rules! whole {
    ([] $($variant:tt)*) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Piece {
            Fix(Fix),
            Goes(Goes),
            $($variant)*
        }
    };
}

// Each file hands its variants, after those it was given, to the next one named here.
counts! { [strikes keys growth life whole] }

/// Every `every`th of `counted` also deals `hits`: the most common piece.
pub const fn every_nth(counted: &'static [Trigger], every: Num, hits: &'static [Take]) -> Piece {
    Piece::EveryNth { counted, every, hits, per_stack: &[], controls: &[] }
}

/// Something the match gives once, which the champion had or not.
pub const fn had_or_not(name: Name) -> Piece {
    Piece::Counter { name, stacks: None, per: &[], max: Some(Num::Said(1)), boosts_of: None, gains: &[] }
}
