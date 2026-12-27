//! The recommendation engine: builds, counter-picks and live advice. Pure functions over the
//! database (`Db`): no state, no clock, no Tauri, nothing platform-specific.
//! Every text is a translation key with its parameters. `screens` is what each screen of the app
//! asks; the app holds no rule of its own about what to recommend. What to buy is worked out by
//! `coach`, which simulates the fights: `plan` asks it and reads its answers.

mod attributes;
pub mod builds;
pub mod counters;
mod db;
mod error;
pub mod history;
pub mod js;
pub mod live;
pub mod plan;
pub mod roles;
pub mod screens;
mod types;

pub use counters::{champion_matchups, pick_of, suggest_counters, CounterQuery};
pub use db::Db;
pub use error::EngineError;
pub use history::{champion_record, counter_nudge};
pub use js::{Field, JsMap};
pub use live::{finished_boots, is_finished_boots, next_purchase, next_skill, plan_item};
pub use roles::infer_roles;
pub use types::*;
