//! The item engine `plan` replaced: it scored each item by rules and picked the build item by item.
//! No screen asks it any more. It is here only so that the two can be compared (`examples/compare`),
//! and goes away as a whole: this folder, `tests/old_items`, the calls to it in `tests/parity` and
//! the texts only its reasons use.

mod core_items;
mod item_effects;
mod item_scoring;
mod lessons;
mod recommend_build;
mod score_items;
mod selection;
mod situational;
mod starters;
mod synergy;
mod weights;

pub use item_effects::{effect_scale, effect_score};
pub use item_scoring::{base_score, conflicts, core_bonus, late_item};
pub use lessons::{item_lessons, Context, ItemLesson};
pub use recommend_build::recommend_build;
pub use score_items::{score_items, Scored};
pub use situational::{situational, SituationalReason};
pub use starters::{pick_boots, pick_starters};
pub use synergy::{synergy, synergy_score};
pub use weights::{weight, weights};
