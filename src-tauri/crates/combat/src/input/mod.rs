//! What a caller hands to the simulator. Every value is final: champion, level, items and runes are
//! already summed by whoever translates them, so nothing here ever knows a name.

mod ability;
mod aim;
mod beside;
mod bonus;
mod control;
mod effect;
mod event;
mod fighter;
mod formula;
mod heals;
mod packet;
mod price;
mod rule;
mod stacks;
mod stats;
mod swap;
mod tag;
mod trigger;

pub use ability::{Ability, Channel, Channeled, Recast, Shape, Shared, Theft};
pub use aim::{Aim, AllyPick};
pub use beside::NthBeside;
pub use bonus::Bonus;
pub use control::{Control, ControlKind, Crowd, Slow};
pub use effect::Effect;
pub use event::{Event, Hitters};
pub use fighter::Fighter;
pub use formula::{Formula, Scope, Stat, Term};
pub use heals::{GivesBack, Heals};
pub use packet::{BoostStat, DamageType, Delivery, Packet, PacketEffect, Resist, StateKind};
pub use price::Growth;
pub use rule::Rule;
pub use stacks::Stacks;
pub use stats::Stats;
pub use swap::SecondAttack;
pub use tag::Tag;
pub use trigger::{Against, Condition, Counted, Filter, RampBy, Strike};
