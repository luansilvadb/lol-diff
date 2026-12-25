//! What the player's own match history teaches.

mod record;

pub(crate) use record::entries;
pub use record::{champion_record, counter_nudge, Nudge, Record, WinRecord};
