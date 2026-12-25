//! The fight itself, as continuous quantities on a time grid: no event is ever "just before" or
//! "just after" another, so the result moves smoothly with every attribute.
//!
//! Distance is kept per pair of enemies rather than as places on a line, so one unit's step never
//! changes who stands between whom. Targets are shares of attention, abilities are tanks that
//! refill and pour, and a death or a threshold inside a step is found by interpolation.

mod absorb;
mod act;
mod aid;
mod aim;
mod attacking;
pub(crate) mod board;
mod casting;
mod coef;
pub(crate) mod constants;
mod counters;
mod deliver;
mod events;
mod extras;
mod grid;
mod inbox;
pub(crate) mod ledger;
pub(crate) mod measure;
mod memory;
mod mend;
mod motion;
mod periodic;
mod procs;
mod put;
mod reflect;
mod release;
pub(crate) mod roster;
pub(crate) mod run;
mod settle;
mod smooth;
mod spill;
mod spread;
mod stacks;
mod state;
mod status;
mod statuses;
mod step;
mod stored;
mod surplus;
mod tally;
mod thresholds;
mod trigger_events;
mod triggers;
mod view;
