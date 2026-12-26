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
mod blow;
pub(crate) mod board;
mod casting;
pub(crate) mod chance;
mod clock;
mod coef;
pub(crate) mod constants;
mod contact;
mod counters;
mod deliver;
mod dodge;
mod dying;
mod empowered;
mod escape;
mod events;
mod extras;
mod focus;
mod grid;
mod guard;
mod harm;
mod inbox;
mod landed;
mod lasting;
mod late;
pub(crate) mod ledger;
pub(crate) mod measure;
mod memory;
mod mend;
mod motion;
mod nth;
mod on_hit;
mod periodic;
mod procs;
mod put;
mod raise;
mod refill;
mod reflect;
mod release;
pub(crate) mod rhythm;
pub(crate) mod roster;
pub(crate) mod run;
mod settle;
mod shared;
mod shred;
mod sides;
pub(crate) mod smooth;
mod spill;
mod spread;
mod stacks;
mod standing;
mod state;
mod status;
mod statuses;
mod step;
mod stored;
mod tags;
mod tally;
mod thresholds;
mod trail;
mod trigger_events;
mod triggers;
mod view;
mod waits;
