//! Curated data the rules read, kept apart from them: the tables are in their own modules.

mod champion_table;
mod champions;
mod tips_table;

pub use champion_table::CHAMPIONS;
pub use champions::{known_class, known_style, ByRole, ChampKnowledge};
pub use tips_table::{BRIEFS, KEYSTONE_TIPS};
