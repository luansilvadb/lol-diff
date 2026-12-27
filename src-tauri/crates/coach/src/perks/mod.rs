//! Runes, stat shards and summoner spells before a match: chosen whole, by the measure the
//! purchases are weighed with, over the path of purchases they go with.

mod advice;
mod depth;
mod improve;
mod outside;
mod page;
mod routes;
mod search;
mod settle;
mod shards;
mod spells;
mod still;
mod teleport;
mod trial;

pub use advice::{advise_perks_with, try_advise_perks, Page, PerkAdvice};
pub(crate) use depth::Depth;
pub(crate) use page::{Loadout, Trees};
pub(crate) use search::{again, search, Found};
pub use settle::settle_perks;
pub(crate) use shards::shards;
pub(crate) use spells::pairs;
pub use still::perks_behind;
pub(crate) use trial::Trial;

/// Whoever is played with it brings it, for what it does outside of the fights simulated here.
const FLASH: u32 = 4;
/// The jungle's item needs it, and nobody else has a use for it.
pub(crate) const SMITE: u32 = 11;
const TELEPORT: u32 = 12;
