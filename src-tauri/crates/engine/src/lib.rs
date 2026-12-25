//! The recommendation engine: builds, counter-picks, rune pages, live advice and team notes. Pure
//! functions over the database (`Db`): no state, no clock, no Tauri, nothing platform-specific.
//! Every text is a translation key with its parameters. `screens` is what each screen of the app
//! asks; the app holds no rule of its own about what to recommend. What to buy is worked out by
//! `coach`, which simulates the fights: `plan` asks it and reads its answers.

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
#[doc(hidden)]
pub mod old_items;
pub mod plan;
pub mod roles;
pub mod runes;
pub mod screens;
pub mod team;
mod types;

pub use counters::{champion_matchups, suggest_counters};
pub use db::Db;
pub use error::EngineError;
pub use history::{champion_record, counter_nudge};
pub use js::{Field, JsMap};
pub use live::{finished_boots, is_finished_boots, next_purchase, next_skill, plan_item};
pub use loadout::closest_page;
pub use roles::infer_roles;
pub use runes::rune_guide;
pub use team::{ally_tips, champion_brief, team_notes, ALLY_RULES};
pub use types::*;
