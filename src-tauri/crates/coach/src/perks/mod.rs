//! Runes, stat shards and summoner spells before a match: chosen whole, by the measure the
//! purchases are weighed with, over the path of purchases they go with.

mod advice;
mod depth;
mod improve;
mod outside;
mod page;
mod search;
mod teleport;
mod trial;

use advisor::Lane;

pub use advice::{
    advise_perks, advise_perks_with, settle_perks, try_advise_perks, Page, PerkAdvice,
};
pub(crate) use depth::Depth;
pub(crate) use page::{Loadout, Trees};
pub(crate) use search::{again, search, Found};
pub(crate) use trial::Trial;

/// Nobody plays without Flash, for what it does outside of the fights simulated here.
const FLASH: u32 = 4;
/// The jungle's item needs it, and nobody else has a use for it.
pub(crate) const SMITE: u32 = 11;
const TELEPORT: u32 = 12;
/// Cleanse, Exhaust, Ghost, Heal, Teleport, Ignite and Barrier.
const OTHERS: [u32; 7] = [1, 3, 6, 7, TELEPORT, 14, 21];

/// What may go with Flash.
fn others(lane: Lane) -> Vec<u32> {
    match lane {
        Lane::Jungle => vec![SMITE],
        _ => OTHERS.to_vec(),
    }
}
