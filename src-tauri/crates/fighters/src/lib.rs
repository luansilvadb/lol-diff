//! From the sheets to the fight: a champion at a level, with items, runes and spells, becomes the
//! `combat::Fighter` the simulator runs. `combat/README.md` says what each piece turns into.
//!
//! `Sheets` is built once, `prepare` works out whatever the items do not change, and
//! `Prepared::with` is the cheap part: it is called thousands of times per recommendation.

mod around;
mod assemble;
mod context;
mod counters;
mod describe;
mod farmed;
mod formula;
mod gear;
mod guess;
mod kit;
mod late;
mod left_out;
mod limits;
mod person;
mod prepared;
mod profile;
mod ranks;
mod sheets;
mod shield;
mod stacks;
mod stats;
mod who;
mod words;

pub use assemble::Origins;
pub use describe::describe;
pub use formula::worth;
pub use left_out::{LeftOut, Why};
pub use person::Person;
pub use prepared::{prepare, Prepared};
pub use sheets::Sheets;
