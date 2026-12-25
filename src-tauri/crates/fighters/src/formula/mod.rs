//! From the sheets' formulas to the simulator's: ranks, levels and stacks become numbers, and the
//! stats that move during a fight stay as terms the simulator reads by itself.

mod expand;
mod lower;
mod number;
mod share;
mod stat;
mod worth;

pub(crate) use lower::{lower, scaled, sum};
pub(crate) use number::{number, own};
pub(crate) use share::share_of;
pub(crate) use stat::goes_with_health;
pub use worth::worth;
