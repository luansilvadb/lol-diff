//! The loaded database with lookup tables, as src/core/data/store.ts builds it.

use std::collections::HashMap;

use gamedata::{Champion, DbMeta, Item, RawDatabase, RuneData, SummonerSpell};
use serde::de::DeserializeOwned;

pub struct Db {
    raw: RawDatabase,
    by_id: HashMap<String, usize>,
    by_key: HashMap<u32, usize>,
    item_by_id: HashMap<u32, usize>,
}

// The position of each record under its key; a repeated key means the last record.
fn index<'a, T: 'a, K: std::hash::Hash + Eq>(records: &'a [T], key: impl Fn(&'a T) -> K) -> HashMap<K, usize> {
    records.iter().enumerate().map(|(at, record)| (key(record), at)).collect()
}

impl Db {
    pub fn new(raw: RawDatabase) -> Self {
        let by_id = index(&raw.champions, |c| c.id.clone());
        let by_key = index(&raw.champions, |c| c.key);
        let item_by_id = index(&raw.items, |i| i.id);
        Db { raw, by_id, by_key, item_by_id }
    }

    /// Reads a database folder: `file` gives the text of one of its files. A file missing or
    /// broken counts as empty.
    pub fn read(mut file: impl FnMut(&str) -> Option<String>) -> Self {
        fn parse<T: DeserializeOwned>(text: Option<String>) -> Option<T> {
            serde_json::from_str(&text?).ok()
        }
        Db::new(RawDatabase {
            meta: parse(file("meta.json")),
            champions: parse(file("champions.json")).unwrap_or_default(),
            items: parse(file("items.json")).unwrap_or_default(),
            runes: parse(file("runes.json")).unwrap_or_default(),
            summoners: parse(file("summoners.json")).unwrap_or_default(),
        })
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

    pub fn champion(&self, id: &str) -> Option<&Champion> {
        self.by_id.get(id).and_then(|&at| self.raw.champions.get(at))
    }

    pub fn champion_by_key(&self, key: u32) -> Option<&Champion> {
        self.by_key.get(&key).and_then(|&at| self.raw.champions.get(at))
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.item_by_id.get(&id).and_then(|&at| self.raw.items.get(at))
    }

    /// The item a request names, if any: the number may be null, negative or not whole.
    pub fn item_of(&self, id: Option<f64>) -> Option<&Item> {
        let id = id?;
        (id.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&id)).then(|| self.item(id as u32)).flatten()
    }
}
