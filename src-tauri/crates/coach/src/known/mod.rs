//! What is known of a match, and how everything unknown is filled in.

mod earned;
mod fill;
mod lanes;
mod seat;
mod since;

pub use lanes::main_lane;
pub use seat::{Item, Match, Seat};

pub(crate) use earned::{earned, spent};
pub(crate) use fill::{fill, Filled, Placed};
pub(crate) use lanes::{assign, rate, Claim, LANES};
pub(crate) use since::dated;
