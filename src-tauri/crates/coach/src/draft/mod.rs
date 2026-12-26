//! What each pick of a draft is worth, all ten champions counted.
//!
//! Nobody has the time to fight every line-up of a draft while the clock of champion select runs.
//! What a pick gets out of a fight is close to what it brings by itself plus what each of the
//! others changes for it, so every pair is fought once for each patch (`measure`), and any draft
//! is read off that table (`note`).

mod answers;
mod apart;
mod bench;
mod clock;
mod company;
mod measure;
mod note;
mod proof;
mod reader;
mod seats;
mod shape;
mod stand;
mod table;

pub use measure::measure;
pub use note::{Note, Part};
pub use proof::{guesses, prove, Guess, Played, Proof};
pub use seats::{Draft, Taken};
pub use table::{DraftTable, Pick, Scenes};

pub(crate) use apart::Apart;
