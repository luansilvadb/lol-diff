//! The fight simulator of LoL Diff: how much more does a fight cost one side than the other?
//!
//! Pure, deterministic mathematics that knows no champion, item or rune and depends on nothing.
//! Callers translate the game into [`Fighter`]s and ask [`simulate`] about a [`Scene`].

mod explain;
mod input;
mod model;
mod outcome;
mod rules;
mod scene;
mod sim;
mod simulate;
mod tuning;

pub use explain::simulate_explained;
pub use model::hijack::taken as with_stolen;
pub use input::{
    Ability, Against, Aim, AllyPick, Bonus, BoostStat, Channel, Channeled, Condition, Control,
    ControlKind, Counted, Crowd, DamageType, Delivery, Effect, Event, Fighter, Filter, Formula,
    GivesBack, Growth, Heals, Hitters, NthBeside, Packet, PacketEffect, RampBy, Recast, Resist, Rule, Scope,
    SecondAttack, Shape, Shared, Slow, Stacks, Stat, StateKind, Stats, Strike, Tag, Term, Theft,
};
pub use outcome::{Contribution, Outcome, Part, SimError, Source};
pub use rules::{control, mitigation, movement, pace, sustain};
pub use scene::Scene;
pub use sim::constants::{MAX_CASTS, MAX_TRIGGERED};
pub use simulate::{simulate, simulate_steady, simulate_tuned, simulate_with_steps};
pub use tuning::{Knob, Tuning, KNOBS};
