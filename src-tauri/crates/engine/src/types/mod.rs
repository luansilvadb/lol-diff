//! Requests and results as they are written in JSON; the app's types of the screens are generated
//! from them (screens/typescript.rs). Fields are declared in the order of the recorded answers
//! (tests/data), which are compared byte for byte.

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
