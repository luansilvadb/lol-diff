//! How strong each champion is in each lane, by the fights alone.
//!
//! Whole matches are drawn, ten champions in the lanes they are played in, each with its usual
//! build and what is usual in the lane by then. The other nine stay, and everyone who plays the
//! lane takes the tenth seat in turns: what changes is the champion's own doing and not that of
//! whoever carries it. No match that was played has a say in it, and neither does how often anybody
//! is picked. Real matches only tell whether the list is right (`check`), lane by lane, and a lane
//! they do not bear out says so.

mod arena;
mod check;
mod draws;
mod field;
mod fights;
mod table;
mod tally;

pub use arena::Arena;
pub use check::{check, proven, real, Interval, Pick, Real, Verdict};
pub use draws::Teams;
pub use field::MINUTES;
pub use fights::Measure;
pub use table::{lane_key, Force, OfLane, Own, KEPT};
pub use tally::Tally;
