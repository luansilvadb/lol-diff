//! Requests and results, as src/core/engine/types.ts (and the files that declare their own)
//! write them in JSON. Fields are declared in the order TypeScript builds its objects in.

mod build;
mod class;
mod counters;
mod learning;
mod loadout;
mod request;
mod text;
mod threats;

pub use build::{Boots, Build, BuildItem, NextPurchase, Part, Purchase, Starter};
pub use class::{BuildClass, ItemStyle};
pub use counters::{CounterPick, CounterRequest, Overrides, Pool};
pub use learning::{LearningEnemy, LearningEntry};
pub use loadout::{Loadout, RecommendedRunes, RunePage, SkillOrder, Spells};
pub use request::{BuildRequest, EnemyItems, EnemyScore, HiddenBoots, ItemIds, Names};
pub(crate) use text::params_of;
pub use text::{ParamValue, Params, Reason, TextKey};
pub use threats::{Defence, Penetration, Threats};
