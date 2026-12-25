//! Putting a champion's sheet together from the records and the texts.

mod ability;
mod aim;
pub mod attack;
pub mod ceiling;
pub mod forms;
mod internal;
mod numbers;
pub mod quotes;

pub use aim::of as aimed;
pub use ability::{ability, passive_cooldown};
pub use internal::limit_passive;
