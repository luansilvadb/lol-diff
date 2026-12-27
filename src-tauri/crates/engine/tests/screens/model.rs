//! A small build over the test database: four items in order, one more that fits the match.

use engine::builds::Setup;
use engine::screens::{MatchBuild, MatchMe};
use engine::{BuildRequest, Db, Field};
use serde_json::{json, Value};

use crate::common::{id, parse};

pub struct Ids {
    pub luden: u32,
    pub boots: u32,
    pub zhonya: u32,
    pub void: u32,
    pub heart: u32,
}

pub fn ids(db: &Db) -> Ids {
    Ids {
        luden: id(db, "Luden's Echo"),
        boots: id(db, "Sorcerer's Shoes"),
        zhonya: id(db, "Zhonya's Hourglass"),
        void: id(db, "Void Staff"),
        heart: id(db, "Frozen Heart"),
    }
}

pub fn total(db: &Db, item: u32) -> f64 {
    let gold = serde_json::to_value(&db.item(item).expect("an item").gold).expect("gold");
    gold["total"].as_f64().expect("a price")
}

pub fn model(db: &Db, owned: &[u32], next: Option<u32>) -> MatchBuild {
    let ids = ids(db);
    let item = |id: u32, key: &str| json!({ "id": id, "reasons": [{ "key": key }] });
    let asked = BuildRequest { champion_id: "Ahri".into(), role: Some("MIDDLE".into()), ..BuildRequest::default() };
    let mut made = Setup::of(db, &asked).expect("a setup").build();
    made.order = vec![ids.luden, ids.boots, ids.zhonya, ids.void];
    made.boots = Some(parse(json!({ "id": ids.boots, "upgrade": Value::Null, "reasons": [{ "key": "build.why.damage" }] })));
    made.core = vec![parse(item(ids.luden, "build.why.lane")), parse(item(ids.zhonya, "build.armor"))];
    made.situational = vec![parse(item(ids.heart, "build.armor"))];
    made.next = match next {
        Some(id) => Field::Value(parse(json!({ "id": id, "cost": total(db, id), "buy": Value::Null, "parts": [] }))),
        None => Field::Null,
    };
    let full_ids = made.order.clone();
    MatchBuild { role: Some("MIDDLE".into()), opponent: None, owned: owned.to_vec(), build: made, full_ids, boots_wait: false }
}

pub fn me(gold: f64, items: &[u32]) -> MatchMe {
    MatchMe { champion_id: Some("Ahri".into()), gold, items: items.iter().map(|&id| Some(f64::from(id))).collect(), ..MatchMe::default() }
}
