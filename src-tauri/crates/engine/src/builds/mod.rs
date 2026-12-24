//! Item builds: scoring each item and picking the build item by item.

mod class_of;
mod core_items;
mod item_effects;
mod item_scoring;
mod item_style;
mod recommend_build;
mod score_items;
mod selection;
mod situational;
mod starters;
mod synergy;
mod threats;
mod weights;

pub use class_of::class_of;
pub use item_effects::{effect_scale, effect_score};
pub use item_scoring::{base_score, conflicts, core_bonus, late_item};
pub use item_style::item_style;
pub use recommend_build::recommend_build;
pub use score_items::{score_items, Scored};
pub use situational::{situational, SituationalReason};
pub use starters::{pick_boots, pick_starters};
pub use synergy::{synergy, synergy_score};
pub use threats::{analyze_threats, threat_lines};
pub use weights::{weight, weights};
