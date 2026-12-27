//! Requests and results as they are written in JSON; the app's types of the screens are generated
//! from them (screens/typescript.rs). Fields are declared in the order of the recorded answers
//! (tests/data), which are compared byte for byte.

mod build;
mod counters;
mod learning;
mod loadout;
mod request;
mod text;

pub use build::{Boots, Build, BuildItem, NextPurchase, Part, Purchase, Starter};
pub use counters::{CounterPick, Evidence, Pool};
pub use learning::{LearningEnemy, LearningEntry};
pub use loadout::{RecommendedRunes, SkillOrder, Spells};
pub use request::{BuildRequest, HiddenBoots, ItemIds, Names};
pub use text::{ParamValue, Params, Reason, TextKey};
