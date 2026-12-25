//! What a caller hands to the simulator. Every value is final: champion, level, items and runes are
//! already summed by whoever translates them, so nothing here ever knows a name.

mod ability;
mod bonus;
mod effect;
mod fighter;
mod formula;
mod packet;
mod stats;

pub use ability::{Ability, Control, ControlKind, Shape, Slow};
pub use bonus::Bonus;
pub use effect::{Against, Condition, Effect};
pub use fighter::Fighter;
pub use formula::Formula;
pub use packet::{Aim, AllyPick, DamageType, Delivery, Packet, PacketEffect};
pub use stats::Stats;
