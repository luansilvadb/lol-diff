//! How a node of the game's records is read. Champions, items and the texts of items keep their
//! formulas in the same kind of node.

use serde_json::Value as Json;

pub fn kind(node: &Json) -> &str {
    node.get("__type").and_then(Json::as_str).unwrap_or("untyped")
}

pub fn field<'a>(node: &'a Json, key: &str) -> Result<&'a Json, String> {
    node.get(key).ok_or_else(|| format!("{} without {key}", kind(node)))
}

/// For the numbers the game leaves out when they are zero.
pub fn number_or_zero(node: &Json, key: &str) -> f64 {
    node.get(key).and_then(Json::as_f64).unwrap_or(0.0)
}
