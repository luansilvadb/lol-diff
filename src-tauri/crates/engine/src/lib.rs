//! The recommendation engine: the app's src/core/engine ported file by file, answering with the
//! same JSON. Pure functions over the database (`Db`): no state, no clock, no Tauri, nothing
//! platform-specific. Every text is a translation key with its parameters.

pub mod archetypes;
mod attributes;
pub mod builds;
pub mod counters;
mod db;
mod error;
pub mod history;
pub mod js;
pub mod knowledge;
pub mod live;
pub mod loadout;
pub mod roles;
pub mod runes;
pub mod team;
mod types;

pub use builds::recommend_build;
pub use counters::{champion_matchups, suggest_counters};
pub use db::Db;
pub use error::EngineError;
pub use history::{champion_record, counter_nudge, item_lessons};
pub use js::{Field, JsMap};
pub use live::{is_finished_boots, next_purchase, next_skill, plan_item};
pub use loadout::closest_page;
pub use roles::infer_roles;
pub use runes::rune_guide;
pub use team::{ally_tips, champion_brief, team_notes, ALLY_RULES};
pub use types::*;
