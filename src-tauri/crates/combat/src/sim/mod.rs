//! The fight itself, as continuous quantities on a time grid: no event is ever "just before" or
//! "just after" another, so the result moves smoothly with every attribute.

mod act;
mod aid;
mod attacking;
mod casting;
pub(crate) mod constants;
mod foes;
mod grid;
mod inbox;
mod lingering;
mod marks;
mod measure;
mod movement;
mod odds;
mod recover;
mod reflect;
mod release;
pub(crate) mod roster;
pub(crate) mod run;
mod settle;
pub(crate) mod smooth;
mod spill;
mod spread;
mod state;
mod statuses;
mod strike;
mod surplus;
mod tally;
mod triggers;
mod turn;
mod view;

pub(crate) use casting::MAX_CASTS;
pub(crate) use measure::Measure;
