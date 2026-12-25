//! Lowers each `Fighter` into the numbers the simulation reads.

pub(crate) mod amount;
pub(crate) mod aura;
pub(crate) mod cast;
mod compile;
mod compile_cast;
mod compile_effects;
pub(crate) mod memory;
pub(crate) mod perks;
pub(crate) mod sanitize;
mod threat;
pub(crate) mod unit;

pub(crate) use compile::unit as compile;
