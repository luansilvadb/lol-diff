//! What each pick of a draft is worth, by what came of the matches already played.
//!
//! A champion wins as often as it does in its lane, whoever plays it with or against whom, and
//! only two more things change that by enough to be told from chance: who it meets there, in the
//! lanes where that counts, and a team that deals one type of damage. All three are measured
//! (`measure`) and kept in one table (`Strength`), and any draft is read off it (`note`).

mod damage;
pub mod measure;
mod note;
mod seats;
mod strength;

pub use damage::Damage;
pub use note::{Note, Part, Source};
pub use seats::{Draft, Taken};
pub use strength::{Counted, Measured, OfLane, Own, Pair, Pairs, Strength, KEPT};
