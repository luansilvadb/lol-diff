//! A small world a test can edit: ten champions and forty items.

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};

use super::{listings, Game};

#[derive(Clone)]
pub struct World {
    pub version: String,
    /// By champion id: its `key` and the base stats a test may change.
    pub champions: BTreeMap<String, Value>,
    pub items: BTreeMap<u32, Value>,
    /// Changes the sources without changing the database built from them.
    pub revision: u32,
    /// champions.json of the fork.
    pub fork: Value,
    pub game: Game,
}

fn champion(n: u32) -> (String, Value) {
    let value = json!({ "key": (100 + n).to_string(), "stats": { "hp": 600, "attackrange": 550 } });
    (format!("C{n:02}"), value)
}

fn item(name: &str, price: u32) -> Value {
    json!({ "name": name, "description": "<stats>25 Move Speed</stats>", "tags": [],
        "gold": { "base": price, "total": price } })
}

impl World {
    pub fn new() -> Self {
        let items = (0..40).map(|n| (1001 + n, item(&format!("Item {n}"), 300 + 10 * n))).collect();
        let champions = (0..10).map(champion).collect();
        let game = Game::default();
        Self { version: "15.1.1".into(), champions, items, revision: 0, fork: json!({}), game }
    }

    pub fn add_champion(&mut self, n: u32) {
        let (id, value) = champion(n);
        self.champions.insert(id, value);
    }

    pub fn price(&mut self, item: u32, price: u32) {
        self.items.get_mut(&item).unwrap()["gold"]["total"] = json!(price);
    }

    /// The folder of the version's patch.
    pub(super) fn patch(&self) -> &str {
        self.version.rsplit_once('.').map_or(self.version.as_str(), |(patch, _)| patch)
    }

    pub fn files(&self) -> HashMap<String, String> {
        let mut files: HashMap<String, String> = self.client_files().into_iter().collect();
        files.extend(self.game_files());
        files.extend(listings(self.patch(), &files));
        files
    }
}
