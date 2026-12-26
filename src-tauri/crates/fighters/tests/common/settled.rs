//! The sheets with one thing settled: an item whose effects grow with the lethality of its owner
//! (Bastionbreaker) has them at what its own lethality makes of them, whatever the owner is left with.
//! Doing more for having it is another effect of the item than getting through armor with it.

use std::sync::OnceLock;

use fighters::Sheets;
use serde_json::{json, Value};

/// And every item in them.
pub fn settled() -> &'static (Sheets, Vec<(u32, String)>) {
    static SETTLED: OnceLock<(Sheets, Vec<(u32, String)>)> = OnceLock::new();
    SETTLED.get_or_init(|| {
        let mut told = serde_json::to_value(super::read_gear()).expect("a sheet is told as it was read");
        for item in told["items"].as_array_mut().into_iter().flatten() {
            let lethality = item["stats"]["Lethality"].as_f64().unwrap_or(0.0);
            settle(&mut item["pieces"], lethality);
        }
        let gear: gamedata::gear::Gear = serde_json::from_value(told).expect("still a sheet");
        let items = gear.items.iter().map(|item| (item.id, item.name.clone())).collect();
        let (champions, kits) = super::read_kits();
        (Sheets::new(&champions, kits, gear), items)
    })
}

/// A term is `c`, by rank, times every factor in `x`.
fn settle(told: &mut Value, lethality: f64) {
    let reads = |factor: &Value| factor["Stat"]["stat"] == "Lethality";
    let all = |told: &Value, key: &str| told[key].as_array().cloned().unwrap_or_default();
    let factors = all(told, "x");
    if factors.iter().any(reads) {
        let by_rank = all(told, "c").iter().map(|c| json!(c.as_f64().unwrap_or(0.0) * lethality)).collect();
        told["c"] = by_rank;
        told["x"] = factors.into_iter().filter(|factor| !reads(factor)).collect();
    }
    match told {
        Value::Array(all) => all.iter_mut().for_each(|one| settle(one, lethality)),
        Value::Object(all) => all.values_mut().for_each(|one| settle(one, lethality)),
        _ => {}
    }
}
