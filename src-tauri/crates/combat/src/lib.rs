//! The fight simulator of LoL Diff: by how many seconds does one side win?
//!
//! Pure, deterministic mathematics that knows no champion, item or rune and depends on nothing.
//! Callers translate the game into [`Fighter`]s and ask [`simulate`] about a [`Scene`].

mod input;
mod model;
mod outcome;
mod rules;
mod scene;
mod sim;
mod simulate;

pub use input::{
    Ability, Against, Aim, AllyPick, Bonus, BoostStat, Channel, Condition, Control, ControlKind,
    Counted, Crowd, DamageType, Delivery, Effect, Event, Fighter, Filter, Formula, Packet,
    PacketEffect, RampBy, Recast, Resist, Rule, Scope, Shape, Slow, Stat, StateKind, Stats, Strike,
    Term,
};
pub use outcome::{Contribution, Outcome, Part, SimError, Source};
pub use rules::{control, mitigation, movement, pace, sustain};
pub use scene::Scene;
pub use simulate::{simulate, simulate_explained, simulate_steady, simulate_with_steps};
