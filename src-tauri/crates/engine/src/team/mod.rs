//! What the team needs to know: champion briefs, tips on each ally and both compositions.

mod ally_tips;
mod briefs;
mod composition;
pub mod predicates;
mod team_notes;
mod text_keys;

pub use ally_tips::{ally_tips, AllyRule, AllyTip, Pick, Seat, ALLY_RULES};
pub use briefs::{champion_brief, Brief};
pub use composition::{team_composition, Composition};
pub use team_notes::{team_notes, Compositions, TeamNotes, TeamQuery};
pub use text_keys::text_keys;
