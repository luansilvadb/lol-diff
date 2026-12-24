//! The order in which a JavaScript object lists its keys.

use gamedata::OrderedMap;

/// A key JavaScript treats as an array index: a canonical integer below 2^32 - 1.
fn array_index(key: &str) -> Option<u32> {
    let n: u32 = key.parse().ok()?;
    (n < u32::MAX && n.to_string() == key).then_some(n)
}

/// `Object.entries`: integer keys in numeric order, then the others as they were inserted.
pub fn entries<V>(map: &OrderedMap<V>) -> Vec<(&String, &V)> {
    let mut entries: Vec<_> = map.iter().collect();
    // A stable sort: the keys that are no index all compare equal and keep their order.
    entries.sort_by_key(|(key, _)| array_index(key).map_or(u64::MAX, u64::from));
    entries
}
