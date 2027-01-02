//! The loaded database with lookup tables, as src/core/data/store.ts builds it.

use std::collections::HashMap;

use gamedata::{
    Champion, DamageType, DbMeta, Item, LaneStart, Lanes, Matchups, RawDatabase, RuneData, SummonerSpell, LANES_FILE,
    MATCHUPS_FILE,
};
use serde::de::DeserializeOwned;

fn parse<T: DeserializeOwned>(text: Option<String>) -> Option<T> {
    serde_json::from_str(&text?).ok()
}

pub struct Db {
    raw: RawDatabase,
    lanes: Lanes,
    matchups: Matchups,
    by_id: HashMap<String, usize>,
    item_by_id: HashMap<u32, usize>,
    /// By what an item turns into, the item.
    bought_as: HashMap<u32, usize>,
}

// The position of each record under its key; a repeated key means the last record.
fn index<'a, T: 'a, K: std::hash::Hash + Eq>(records: &'a [T], key: impl Fn(&'a T) -> K) -> HashMap<K, usize> {
    records.iter().enumerate().map(|(at, record)| (key(record), at)).collect()
}

impl Db {
    pub fn new(raw: RawDatabase, lanes: Lanes, matchups: Matchups) -> Self {
        let by_id = index(&raw.champions, |c| c.id.clone());
        let item_by_id = index(&raw.items, |i| i.id);
        let turned = raw.items.iter().enumerate().flat_map(|(at, item)| item.becomes.iter().map(move |id| (*id, at)));
        let bought_as = turned.collect();
        Db { raw, lanes, matchups, by_id, item_by_id, bought_as }
    }

    /// Reads a database folder: `file` gives the text of one of its files. A file missing or
    /// broken counts as empty.
    pub fn read(mut file: impl FnMut(&str) -> Option<String>) -> Self {
        let raw = RawDatabase {
            meta: parse(file("meta.json")),
            champions: parse(file("champions.json")).unwrap_or_default(),
            items: parse(file("items.json")).unwrap_or_default(),
            runes: parse(file("runes.json")).unwrap_or_default(),
            summoners: parse(file("summoners.json")).unwrap_or_default(),
        };
        let lanes = parse(file(LANES_FILE)).unwrap_or_default();
        Db::new(raw, lanes, parse(file(MATCHUPS_FILE)).unwrap_or_default())
    }

    pub fn meta(&self) -> Option<&DbMeta> {
        self.raw.meta.as_ref()
    }

    pub fn champions(&self) -> &[Champion] {
        &self.raw.champions
    }

    pub fn items(&self) -> &[Item] {
        &self.raw.items
    }

    pub fn runes(&self) -> &RuneData {
        &self.raw.runes
    }

    pub fn summoners(&self) -> &[SummonerSpell] {
        &self.raw.summoners
    }

    pub fn matchups(&self) -> &Matchups {
        &self.matchups
    }

    /// Whether enough people play the champion in the lane for it to have a list of its own there.
    pub fn is_played(&self, champion: &str, lane: &str) -> bool {
        self.lanes.get(champion).is_some_and(|lanes| lanes.contains_key(lane))
    }

    /// What a champion starts from in a lane; in one it is not played in, as in its most usual.
    pub fn start(&self, champion: &str, lane: Option<&str>) -> Option<&LaneStart> {
        let lanes = self.lanes.get(champion)?;
        lane.and_then(|lane| lanes.get(lane)).or_else(|| lanes.values().next())
    }

    pub fn champion(&self, id: &str) -> Option<&Champion> {
        self.by_id.get(id).and_then(|&at| self.raw.champions.get(at))
    }

    /// The type of damage a champion deals.
    pub fn damage(&self, id: &str) -> Option<DamageType> {
        self.champion(id).map(|champion| champion.damage_type)
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.item_by_id.get(&id).and_then(|&at| self.raw.items.get(at))
    }

    /// An item somebody holds, by what it was bought as: some turn into another that no shop lists.
    pub fn held(&self, id: u32) -> Option<&Item> {
        self.item(id).or_else(|| self.bought_as.get(&id).and_then(|&at| self.raw.items.get(at)))
    }

    /// The item a request names, if any: the number may be null, negative or not whole.
    pub fn item_of(&self, id: Option<f64>) -> Option<&Item> {
        self.item(whole(id)?)
    }
}

/// An id as the client and the game send them: null, negative or not whole is none.
pub(crate) fn whole(id: Option<f64>) -> Option<u32> {
    id.filter(|id| id.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(id)).map(|id| id as u32)
}
