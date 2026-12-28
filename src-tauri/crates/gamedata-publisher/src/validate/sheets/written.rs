//! All the damage written in a champion's sheet, under any condition and in any piece, so that a
//! number read as zero shows wherever it stands.

use std::collections::BTreeMap;

use serde_json::Value;

use super::measure::{dealt_again, landing, listed, name};

// What `read` finds anywhere under `part`, added up.
fn under(part: &Value, read: fn(&Value) -> Option<f64>) -> f64 {
    let below: f64 = match part {
        Value::Object(map) => map.values().map(|part| under(part, read)).sum(),
        Value::Array(list) => list.iter().map(|part| under(part, read)).sum(),
        _ => 0.0,
    };
    read(part).unwrap_or(0.0) + below
}

// A hit of damage, on any condition. At the last rank, so that it reads the same wherever it moves to.
fn hit(part: &Value) -> Option<f64> {
    landing(part, u8::MAX).map(|(_, hit)| hit.damage)
}

// The key a piece of the mechanics names; the passive's where it names none.
fn key_of(piece: &Value) -> &str {
    let mut bodies = piece.as_object().into_iter().flat_map(|piece| piece.values());
    bodies.find_map(|body| body.get("slot")?.as_str()).unwrap_or("P")
}

/// All the damage written for one ability, in its own hits and in the pieces of the mechanics.
/// `again` is the share of other damage it deals on top: no amount, so it is told apart.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Written {
    pub own: f64,
    pub mechanics: f64,
    pub again: f64,
}

impl Written {
    pub fn all(self) -> f64 {
        self.own + self.mechanics
    }
}

pub(super) fn written(kit: &Value) -> BTreeMap<String, Written> {
    let mut all = BTreeMap::<String, Written>::new();
    for ability in listed(kit, "abilities") {
        let total = all.entry(name(ability)).or_default();
        total.own += under(ability, hit);
        total.again += under(ability, dealt_again);
    }
    for piece in listed(kit, "mechanics") {
        let total = all.entry(key_of(piece).to_string()).or_default();
        total.mechanics += under(piece, hit);
        total.again += under(piece, dealt_again);
    }
    all
}
