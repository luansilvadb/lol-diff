//! Numbers must be numbers, and none of the database's is ever negative.

use gamedata::cdn::codes;
use gamedata::{GoldValue, OrderedMap};
use serde_json::Value;

use super::{Database, Reasons};

/// The fields of a record that hold numbers.
const NUMERIC: [&str; 8] = ["info", "stats", "ratings", "traits", "scaling", "positionRates", "gold", "features"];

fn walk(path: &str, value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Null => out.push(path.to_string()),
        Value::Object(map) => map.iter().for_each(|(key, value)| walk(&format!("{path}.{key}"), value, out)),
        _ => {}
    }
}

/// The numeric fields of a raw record that are null (how NaN and infinity are written).
/// `positionRates` itself may be null.
pub(super) fn nulls(record: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for key in NUMERIC {
        for (name, value) in record.get(key).and_then(Value::as_object).into_iter().flatten() {
            walk(&format!("{key}.{name}"), value, &mut out);
        }
    }
    out
}

fn not_negative((who, id): (&str, &str), field: &str, values: &OrderedMap<f64>, reasons: &mut Reasons) {
    for (name, value) in values {
        if !value.is_finite() || *value < 0.0 {
            let case = format!("{who}: {field}.{name} is {value}");
            reasons.add(codes::BAD_NUMBER, format!("{id} {field}.{name}"), case);
        }
    }
}

pub(super) fn check(db: &Database, reasons: &mut Reasons) {
    for c in &db.champions {
        let maps = [("info", &c.info), ("stats", &c.stats), ("ratings", &c.ratings), ("traits", &c.traits)];
        let id = format!("champion {}", c.id);
        let who = (c.id.as_str(), id.as_str());
        for (field, values) in maps {
            not_negative(who, field, values, reasons);
        }
        if let Some(rates) = &c.position_rates {
            not_negative(who, "positionRates", rates, reasons);
        }
        if let Some(scaling) = &c.scaling {
            let ratios = [("ap".to_string(), scaling.ap), ("ad".to_string(), scaling.ad)].into_iter().collect();
            not_negative(who, "scaling", &ratios, reasons);
        }
    }
    for item in &db.items {
        let amount = |(name, value): (&String, &GoldValue)| match value {
            GoldValue::Amount(amount) => Some((name.clone(), *amount)),
            GoldValue::Flag(_) => None,
        };
        let (name, id) = (format!("{} ({})", item.name_en, item.id), format!("item {}", item.id));
        let who = (name.as_str(), id.as_str());
        not_negative(who, "gold", &item.gold.iter().filter_map(amount).collect(), reasons);
        not_negative(who, "stats", &item.features.stats, reasons);
        if let Some(values) = &item.features.values {
            not_negative(who, "values", values, reasons);
        }
    }
}
