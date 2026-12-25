//! A slice of the engine's own test database: the four lane enemies of the sweep and one more
//! champion, with every item.

use std::fs;
use std::path::{Path, PathBuf};

use engine::Db;
use serde_json::{json, Value};

const IDS: [&str; 5] = ["Ahri", "Darius", "Garen", "Jinx", "Leona"];

#[derive(Clone)]
pub struct Slim {
    pub champions: Vec<Value>,
    pub items: Vec<Value>,
    pub runes: Value,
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
        Self { champions, items: list("items.json"), runes: read("runes.json") }
    }

    fn text(&self, file: &str) -> Option<String> {
        match file {
            "champions.json" => Some(json!(self.champions).to_string()),
            "items.json" => Some(json!(self.items).to_string()),
            "runes.json" => Some(self.runes.to_string()),
            _ => fs::read_to_string(source().join(file)).ok(),
        }
    }

    pub fn db(&self) -> Db {
        Db::read(|file| self.text(file))
    }

    pub fn write(&self, folder: &Path) {
        for file in ["meta.json", "champions.json", "items.json", "runes.json", "summoners.json"] {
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

    pub fn without_champion(mut self, id: &str) -> Self {
        self.champions.retain(|champion| champion["id"] != id);
        self
    }

    pub fn without_items(mut self, names: &[&str]) -> Self {
        self.items.retain(|item| !names.iter().any(|name| item["nameEn"] == *name));
        self
    }
}
