//! The judge from outside: whether the bag the simulator likes best wins more matches. Matches that
//! were really played are read with what each of the ten held at some minutes, each bag is given
//! the value the simulator sees in it, and who won says how much of that value was there. For
//! development only.
//!
//! Nobody is asked what others buy: the one thing that counts is who won. People are only held
//! against others with the same champion in the same lane at the same minute, with as much gold.

mod bag;
mod equal;
mod fold;
mod foretell;
mod fought;
mod group;
mod later;
mod moment;
mod read;
mod record;
mod regress;
mod share;
mod verdict;
mod worth;

pub use bag::{bags, Bag, Pieces, PIECES};
pub(crate) use equal::bends;
pub use equal::Equal;
pub use fold::{fold, Halves};
pub use foretell::{foretell, Foretold};
pub use group::{Class, Situation};
pub use later::{later, Later};
pub use moment::{moments, Moment, Person};
pub use read::{games, Read};
pub use record::{Game, Seen};
pub use regress::{levelled, regress, Row};
pub use share::share;
pub use verdict::{values, verdict, Gold, Line, Verdict};
pub use worth::{in_stats, Stats};
