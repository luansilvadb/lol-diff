//! Putting a champion's sheet together from the records and the texts.

mod ability;
mod aim;
pub mod attack;
pub mod by_rank;
pub mod ceiling;
mod fades;
mod flight;
pub mod forms;
mod given;
mod health_cost;
mod internal;
mod leap;
pub mod lone;
mod numbers;
pub mod quotes;
mod restores;
mod skillshot;
pub mod state;
mod stops;
pub mod unmarked;
mod upkeep;

pub(crate) use ability::{cooldown, tooltip};

pub use ability::{ability, passive_cooldown};
pub use aim::{settle, Aim};
pub use flight::flies_straight;
pub use given::OF_THE_ENEMY;
pub use internal::limit_passive;
pub use numbers::range;
pub use restores::restores;
pub use stops::at_the_nearest;
