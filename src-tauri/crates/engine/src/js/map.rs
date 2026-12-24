//! A JSON object read as JavaScript keeps it: array indexes first, ascending, then the other
//! keys as they came. The engine walks the request's objects, so the order can change an answer.
//! Read it from the JSON text: a `serde_json::Value` in between would sort the keys.

use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JsMap<V>(IndexMap<String, V>);

// The place of a key: a canonical array index goes by its number, any other key after those.
fn place(key: &str) -> (u8, u32) {
    match key.parse::<u32>() {
        Ok(n) if n != u32::MAX && n.to_string() == key => (0, n),
        _ => (1, 0),
    }
}

impl<V> JsMap<V> {
    pub fn get(&self, key: &str) -> Option<&V> {
        self.0.get(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.0.iter().map(|(key, value)| (key.as_str(), value))
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.0.values()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn ordered(mut map: IndexMap<String, V>) -> Self {
        // A stable sort: the other keys keep the order they came in.
        map.sort_by(|a, _, b, _| place(a).cmp(&place(b)));
        JsMap(map)
    }
}

impl<V> Default for JsMap<V> {
    fn default() -> Self {
        JsMap(IndexMap::new())
    }
}

impl<V> FromIterator<(String, V)> for JsMap<V> {
    /// Like `Object.fromEntries`: a repeated key keeps its first place and its last value.
    fn from_iter<I: IntoIterator<Item = (String, V)>>(entries: I) -> Self {
        Self::ordered(entries.into_iter().collect())
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for JsMap<V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        IndexMap::deserialize(deserializer).map(Self::ordered)
    }
}
