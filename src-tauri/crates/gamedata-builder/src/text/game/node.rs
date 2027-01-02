//! How a node of the game's formulas is read.

use serde_json::Value;

pub(super) fn kind(node: &Value) -> &str {
    node.get("__type").and_then(Value::as_str).unwrap_or("untyped")
}

/// For the numbers the game leaves out when they are zero.
pub(super) fn number_or_zero(node: &Value, key: &str) -> f64 {
    node.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}
