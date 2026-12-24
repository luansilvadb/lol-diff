//! A small world of source files a test can edit: ten champions and forty items.

use std::collections::{BTreeMap, HashMap};

use gamedata_builder::source::{DDRAGON, FORK, MERAKI};
use serde_json::{json, Value};

use super::{Game, Meraki};

#[derive(Clone)]
pub struct World {
    pub version: String,
    /// championFull.json entries by champion id.
    pub champions: BTreeMap<String, Value>,
    pub items: BTreeMap<u32, Value>,
    /// Changes the sources without changing the database built from them.
    pub revision: u32,
    pub meraki: Meraki,
    pub game: Game,
}

fn champion(n: u32) -> (String, Value) {
    let id = format!("C{n:02}");
    let spell = |key: &str| {
        json!({ "name": key, "description": "Deals damage.", "cooldownBurn": "7", "costBurn": "60", "rangeBurn": "900",
            "maxrank": 5, "range": [900], "image": { "full": format!("{id}{key}.png") } })
    };
    let value = json!({ "id": id, "key": (100 + n).to_string(), "name": id, "title": "the Test", "blurb": "A test.",
        "tags": ["Mage"], "partype": "Mana", "info": { "attack": 3, "defense": 4, "magic": 8, "difficulty": 5 },
        "stats": { "hp": 600, "attackrange": 550 },
        "passive": { "name": "Passive", "description": "Heals.", "image": { "full": format!("{id}P.png") } },
        "spells": (["Q", "W", "E", "R"].map(spell)) });
    (id, value)
}

fn item(name: &str, price: u32) -> Value {
    json!({ "name": name, "description": "<stats>25 Move Speed</stats>", "tags": [],
        "gold": { "base": price, "total": price, "sell": 100, "purchasable": true }, "maps": { "11": true } })
}

impl World {
    pub fn new() -> Self {
        let items = (0..40).map(|n| (1001 + n, item(&format!("Item {n}"), 300 + 10 * n))).collect();
        let champions = (0..10).map(champion).collect();
        let (meraki, game) = Default::default();
        Self { version: "15.1.1".into(), champions, items, revision: 0, meraki, game }
    }

    pub fn add_champion(&mut self, n: u32) {
        let (id, value) = champion(n);
        self.champions.insert(id, value);
    }

    pub fn price(&mut self, item: u32, price: u32) {
        self.items.get_mut(&item).unwrap()["gold"]["total"] = json!(price);
    }

    pub fn files(&self) -> HashMap<String, String> {
        let runes = json!([{ "id": 8100, "key": "Domination", "name": "Domination", "icon": "perk-images/D.png",
            "slots": [{ "runes": [{ "id": 8112, "key": "E", "name": "E", "icon": "perk-images/E.png", "shortDesc": "Burst." }] }] }]);
        let spells = json!({ "SummonerFlash": { "id": "SummonerFlash", "key": "4", "name": "Flash", "description": "Blink.",
            "cooldownBurn": "300", "modes": ["CLASSIC"], "image": { "full": "SummonerFlash.png" } } });
        let items: serde_json::Map<String, Value> =
            self.items.iter().map(|(id, item)| (id.to_string(), item.clone())).collect();
        let mut files = HashMap::new();
        files.insert(format!("{DDRAGON}/api/versions.json"), json!([self.version]));
        for locale in ["en_US", "pt_BR"] {
            let base = format!("{DDRAGON}/cdn/{}/data/{locale}", self.version);
            let champions = json!({ "data": self.champions, "revision": self.revision });
            files.insert(format!("{base}/championFull.json"), champions);
            files.insert(format!("{base}/item.json"), json!({ "data": items }));
            files.insert(format!("{base}/runesReforged.json"), runes.clone());
            files.insert(format!("{base}/summoner.json"), json!({ "data": spells }));
        }
        files.insert(format!("{FORK}/champions.json"), self.meraki.champions.clone());
        files.insert(format!("{MERAKI}/items.json"), self.meraki.items.clone());
        let files = files.into_iter().map(|(url, value)| (url, value.to_string()));
        files.chain(self.game_files()).collect()
    }
}
