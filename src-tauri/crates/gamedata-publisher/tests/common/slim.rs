//! A slice of the engine's own test database: the four lane enemies of the sweep and one more
//! champion, with every item, sheets made up for them and a usual build in every position.

use std::fs;
use std::path::{Path, PathBuf};

use engine::Db;
use serde_json::{json, Map, Value};

use super::made_up::{gear, kits, named};
use super::pairs::alike;

const IDS: [&str; 5] = ["Ahri", "Darius", "Garen", "Jinx", "Leona"];
const FILES: [&str; 9] = [
    "meta.json", "champions.json", "items.json", "runes.json", "summoners.json", "kits.json", "gear.json", "typical.json",
    "draft.json",
];

// The first six the shop has are the build.
const MARKSMAN: [&str; 7] = [
    "Infinity Edge", "Berserker's Greaves", "Kraken Slayer", "Yun Tal Wildarrows", "Bloodthirster", "Guardian Angel",
    "Phantom Dancer",
];
const FIGHTER: [&str; 7] = [
    "Trinity Force", "Plated Steelcaps", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Eclipse", "Titanic Hydra",
];

#[derive(Clone)]
pub struct Slim {
    pub champions: Vec<Value>,
    pub items: Vec<Value>,
    pub runes: Value,
    /// Champions left without a combat sheet.
    unknown: Vec<String>,
    // Whoever does not buy as the others do.
    buys: Vec<(String, Vec<&'static str>)>,
}

fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/tests/data/db")
}

fn read(name: &str) -> Value {
    serde_json::from_str(&fs::read_to_string(source().join(name)).unwrap()).unwrap()
}

impl Slim {
    pub fn new() -> Self {
        let list = |name: &str| read(name).as_array().unwrap().clone();
        let mut champions = list("champions.json");
        champions.retain(|champion| IDS.iter().any(|id| champion["id"] == *id));
        Self { champions, items: list("items.json"), runes: read("runes.json"), unknown: Vec::new(), buys: Vec::new() }
    }

    fn typical(&self) -> Value {
        let build = |id: &Value| {
            let own = self.buys.iter().find(|(who, _)| *id == *who.as_str()).map(|(_, names)| names.as_slice());
            let mut order = named(&self.items, own.unwrap_or(if *id == "Jinx" { &MARKSMAN } else { &FIGHTER }));
            order.truncate(6);
            json!({ "start": named(&self.items, &["Doran's Blade"]), "order": order, "runes": [], "shards": [], "spells": [] })
        };
        let lanes = |champion: &Value| {
            let lanes = champion["positions"].as_array().unwrap().iter();
            let lanes: Map<String, Value> = lanes.map(|lane| (lane.as_str().unwrap().into(), build(&champion["id"]))).collect();
            (champion["id"].as_str().unwrap().to_string(), json!(lanes))
        };
        let cast = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"].into_iter().zip(["Garen", "Darius", "Ahri", "Jinx", "Leona"]);
        let here = |id: &str| self.champions.iter().any(|champion| champion["id"] == id);
        let cast = cast.map(|(lane, id)| {
            let stands = if here(id) { json!(id) } else { self.champions[0]["id"].clone() };
            (lane.to_string(), json!([{ "champion": stands, "share": 1.0 }]))
        });
        let builds: Map<String, Value> = self.champions.iter().map(lanes).collect();
        json!({ "patch": "1.1", "cast": Map::from_iter(cast), "builds": builds, "ranks": {} })
    }

    fn text(&self, file: &str) -> Option<String> {
        match file {
            "champions.json" => Some(json!(self.champions).to_string()),
            "items.json" => Some(json!(self.items).to_string()),
            "runes.json" => Some(self.runes.to_string()),
            "kits.json" => {
                let known = |champion: &&Value| !self.unknown.iter().any(|id| champion["id"] == *id);
                Some(kits(&self.champions.iter().filter(known).cloned().collect::<Vec<_>>()).to_string())
            }
            "gear.json" => Some(gear(&self.items).to_string()),
            "typical.json" => Some(self.typical().to_string()),
            "draft.json" => Some(alike(&self.typical()).to_string()),
            _ => fs::read_to_string(source().join(file)).ok(),
        }
    }

    pub fn db(&self) -> Db {
        Db::read(|file| self.text(file))
    }

    pub fn write(&self, folder: &Path) {
        for file in FILES {
            fs::write(folder.join(file), self.text(file).unwrap()).unwrap();
        }
    }

    /// Champion and position pairs.
    pub fn pairs(&self) -> u32 {
        self.champions.iter().map(|c| c["positions"].as_array().unwrap().len() as u32).sum()
    }

    pub fn positions(mut self, id: &str, roles: &[&str]) -> Self {
        let champion = self.champions.iter_mut().find(|champion| champion["id"] == id).unwrap();
        champion["positions"] = json!(roles);
        self
    }

    pub fn without_sheet(mut self, id: &str) -> Self {
        self.unknown.push(id.into());
        self
    }

    pub fn buying(mut self, id: &str, names: &[&'static str]) -> Self {
        self.buys.push((id.into(), names.to_vec()));
        self
    }

    pub fn without_champion(mut self, id: &str) -> Self {
        self.champions.retain(|champion| champion["id"] != id);
        self
    }

    pub fn without_items(mut self, names: &[&str]) -> Self {
        self.items.retain(|item| !names.iter().any(|name| item["nameEn"] == *name));
        self
    }
}
