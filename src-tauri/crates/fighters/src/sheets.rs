use std::collections::HashMap;

use gamedata::gear::{Gear, ItemSheet, RuneSheet, ShardSheet, SpellSheet};
use gamedata::kit::Kit;
use gamedata::{kit_key, Champion, Kits};

use crate::kit::settled;

/// Every sheet, by the name or number it is asked for. Built once.
pub struct Sheets {
    champions: HashMap<String, Champion>,
    /// With what is only there sometimes already averaged.
    kits: Kits,
    items: Vec<ItemSheet>,
    /// Where each item is in `items`.
    places: HashMap<u32, usize>,
    runes: HashMap<u32, RuneSheet>,
    shards: HashMap<u32, ShardSheet>,
    spells: HashMap<u32, SpellSheet>,
}

impl Sheets {
    pub fn new(champions: &[Champion], kits: Kits, gear: Gear) -> Self {
        Self {
            champions: champions.iter().map(|c| (kit_key(&c.id), c.clone())).collect(),
            kits: kits.into_iter().map(|(key, kit)| (key, settled(kit))).collect(),
            places: gear.items.iter().enumerate().map(|(place, item)| (item.id, place)).collect(),
            items: gear.items,
            runes: gear.runes.into_iter().map(|rune| (rune.id, rune)).collect(),
            shards: gear.shards.into_iter().map(|shard| (shard.id, shard)).collect(),
            spells: gear.spells.into_iter().map(|spell| (spell.id, spell)).collect(),
        }
    }

    pub(crate) fn champion(&self, id: &str) -> Option<(&Champion, &Kit)> {
        let key = kit_key(id);
        Some((self.champions.get(&key)?, self.kits.get(&key)?))
    }

    pub fn items(&self) -> impl Iterator<Item = &ItemSheet> {
        self.items.iter()
    }

    pub fn runes(&self) -> impl Iterator<Item = &RuneSheet> {
        self.runes.values()
    }

    pub fn champions(&self) -> impl Iterator<Item = &Champion> {
        self.champions.values()
    }

    /// An item and its place among all of them.
    pub(crate) fn item(&self, id: u32) -> Option<(usize, &ItemSheet)> {
        let place = *self.places.get(&id)?;
        Some((place, self.items.get(place)?))
    }

    pub(crate) fn rune(&self, id: u32) -> Option<&RuneSheet> {
        self.runes.get(&id)
    }

    pub(crate) fn shard(&self, id: u32) -> Option<&ShardSheet> {
        self.shards.get(&id)
    }

    pub(crate) fn spell(&self, id: u32) -> Option<&SpellSheet> {
        self.spells.get(&id)
    }
}
