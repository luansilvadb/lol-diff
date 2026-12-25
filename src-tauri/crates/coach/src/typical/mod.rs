//! What champions usually buy, and who usually plays each lane. Made by the engine itself
//! (`generate`), kept in `typical.json`, and never written by hand.

mod cast;
mod generate;
mod measured;
mod perks;
mod plan;
mod range;
mod simple;
mod table;
mod ties;
mod traits;

pub(crate) use crate::perks::SMITE;
pub use generate::{generate, Progress, ROUNDS};
pub(crate) use measured::everyone;
pub(crate) use simple::holding;
pub(crate) use table::lane_name;
pub use table::{Build, Extra, Tied, Typical};
