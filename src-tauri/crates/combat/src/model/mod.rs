//! Lowers each `Fighter` into the numbers the simulation reads. Everything that does not change
//! during a fight is worked out here, so that no step walks a formula or allocates.

pub(crate) mod amount;
pub(crate) mod aura;
pub(crate) mod cast;
mod compile;
mod compile_cast;
mod compile_counted;
mod compile_defense;
mod compile_effects;
mod compile_extras;
pub(crate) mod compile_swap;
mod compile_give;
pub(crate) mod compile_heals;
mod compile_packet;
mod compile_reach;
mod compile_rules;
mod compile_time;
mod compile_waits;
pub(crate) mod defense;
pub(crate) mod geometry;
pub(crate) mod hijack;
mod lower;
pub(crate) mod modifier;
pub(crate) mod offense;
pub(crate) mod parcel;
pub(crate) mod past_death;
pub(crate) mod payload;
pub(crate) mod sanitize;
mod sanitize_words;
pub(crate) mod slots;
mod stack;
mod stat_value;
mod threat;
pub(crate) mod unit;

pub(crate) use compile::roster;
