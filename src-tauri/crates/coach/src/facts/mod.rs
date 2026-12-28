//! Whether the simulated fights look like real ones: matches that were played are fought again by
//! the simulator, and each player's share of the damage, of what was taken and of the deaths of
//! their team is held against what really happened. For development only.

mod compare;
mod deadly;
mod deeds;
mod kinds;
mod lanes;
mod moment;
pub mod often;
mod own;
mod pace;
mod people;
mod read;
mod record;
mod replay;
mod row;
mod shares;

pub use compare::{compare, Comparison, Group};
pub use deadly::deadly;
pub(crate) use deadly::deadly_by;
pub use deeds::{damage_kinds, Deeds};
pub(crate) use moment::margins;
pub(crate) use own::{own, Own};
pub use pace::{pace, LanePace, Pace};
pub use read::{sample, Tier};
pub use record::{Kill, Near, Played, Player};
pub use replay::{even_errors, replays, Replay};
pub use row::Row;
pub use shares::{Shares, MEASURES};
