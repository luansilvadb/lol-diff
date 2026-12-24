//! Rune page, summoner spells and skill order.

mod client_page;
mod keystone_pages;
mod presets;
mod recommend_loadout;
mod rune_pages;
mod skills;

pub use client_page::{closest_page, ClientPage, PageIds};
pub use keystone_pages::{keystone_page, KeystonePage};
pub use presets::{role_preset, tune, RunePreset, Tuned};
pub use recommend_loadout::recommend_loadout;
pub use rune_pages::{resolve_runes, typical_keystone};
pub use skills::{pick_spells, skill_order, SpellPick};
