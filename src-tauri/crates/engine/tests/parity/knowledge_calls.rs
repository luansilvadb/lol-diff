//! The curated tables against TypeScript's. Lookup tables compare as JSON values; the counter
//! lists and the ally rules also compare in order, which answers depend on.

use engine::old_items::weights;
use engine::js::to_json;
use engine::knowledge::{ByRole, ARCH_BEATS, BRIEFS, CHAMPIONS, COUNTERS, KEYSTONE_TIPS};
use engine::{ItemStyle, ALLY_RULES};
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::calls::Answer;

fn by_role<T: Serialize>(value: &ByRole<T>) -> Value {
    match value {
        ByRole::All(value) => json!(value),
        ByRole::Per(map) => Value::Object(map.iter().map(|(role, value)| (role.to_string(), json!(value))).collect()),
    }
}

fn champions() -> Value {
    let entry = |(id, known): &(&str, engine::knowledge::ChampKnowledge)| {
        let mut out = Map::new();
        out.extend(known.max.as_ref().map(|v| ("max".to_string(), by_role(v))));
        out.extend(known.ks.as_ref().map(|v| ("ks".to_string(), by_role(v))));
        out.extend(known.cls.as_ref().map(|v| ("cls".to_string(), by_role(v))));
        out.extend(known.style.as_ref().map(|v| ("style".to_string(), by_role(v))));
        (id.to_string(), Value::Object(out))
    };
    Value::Object(CHAMPIONS.iter().map(entry).collect())
}

fn object<'a, T: Serialize + 'a>(entries: impl Iterator<Item = (String, &'a T)>) -> Value {
    Value::Object(entries.map(|(key, value)| (key, json!(value))).collect())
}

fn style_weights() -> Value {
    let of = |style: ItemStyle| {
        let stats: Map<String, Value> = weights(style).iter().map(|(stat, w)| (stat.to_string(), json!(w))).collect();
        (json!(style).as_str().unwrap_or_default().to_string(), Value::Object(stats))
    };
    Value::Object(ItemStyle::ALL.into_iter().map(of).collect())
}

// JSON numbers as f64, so that 1 and 1.0 are the same weight.
fn normal(value: Value) -> Value {
    match value {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(list) => Value::Array(list.into_iter().map(normal).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(k, v)| (k, normal(v))).collect()),
        other => other,
    }
}

pub fn check(args: &str, expected: &str) -> Answer {
    let Ok(args) = serde_json::from_str::<Value>(args) else { return Answer::Known(false) };
    let table = args["table"].as_str().unwrap_or_default();
    let ours = match table {
        "champions" => champions(),
        "counters" => json!(COUNTERS),
        "briefs" => object(BRIEFS.iter().map(|(id, key)| (id.to_string(), key))),
        "tips" => json!(KEYSTONE_TIPS),
        "beats" => object(ARCH_BEATS.iter().map(|(a, beaten)| (a.to_string(), beaten))),
        "weights" => style_weights(),
        "allyRules" => json!(ALLY_RULES.iter().map(|(key, _)| *key).collect::<Vec<_>>()),
        _ => return Answer::Known(false),
    };
    Answer::Known(if matches!(table, "counters" | "tips" | "allyRules") {
        to_json(&ours).is_ok_and(|json| json == expected)
    } else {
        serde_json::from_str::<Value>(expected).is_ok_and(|theirs| normal(theirs) == normal(ours))
    })
}
