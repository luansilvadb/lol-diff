//! What the player's own match history teaches.

mod learning;
mod record;

pub use learning::{item_lessons, Context, ItemLesson};
pub use record::{champion_record, counter_nudge, Nudge, Record, WinRecord};
