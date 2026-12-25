//! A formula's `Stacks` factor has to be something a fight can answer: a stat of the owner, by its
//! `GearStat` name, or a count the same sheet fills. Anything else is a silent zero.

use std::collections::BTreeSet;

use gamedata::gear::GearStat;
use serde_json::Value as Json;

use super::Finding;

/// The effects that fill a count by the name they carry.
const FILLING: [&str; 2] = ["Store", "Gauge"];

fn name_of(node: &Json) -> Option<&str> {
    node.get("name").and_then(Json::as_str)
}

fn walk<'a>(node: &'a Json, asked: &mut BTreeSet<&'a str>, filled: &mut BTreeSet<&'a str>) {
    match node {
        Json::Object(fields) => {
            for (key, value) in fields {
                if key == "Stacks" {
                    asked.extend(value.as_str());
                } else if FILLING.contains(&key.as_str()) {
                    filled.extend(name_of(value));
                } else if key == "growth" {
                    filled.extend(value.as_array().into_iter().flatten().filter_map(name_of));
                }
                walk(value, asked, filled);
            }
        }
        Json::Array(entries) => entries.iter().for_each(|entry| walk(entry, asked, filled)),
        _ => {}
    }
}

fn is_stat(name: &str) -> bool {
    serde_json::from_value::<GearStat>(Json::String(name.to_string())).is_ok()
}

/// The counts a sheet's formulas ask for that nothing gives them.
pub fn unfed(subject: &str, sheet: serde_json::Result<Json>) -> Vec<Finding> {
    let Ok(sheet) = sheet else {
        return vec![Finding::new(subject, "the sheet does not serialize")];
    };
    let (mut asked, mut filled) = (BTreeSet::new(), BTreeSet::new());
    walk(&sheet, &mut asked, &mut filled);
    let lost = asked.into_iter().filter(|name| !filled.contains(name) && !is_stat(name));
    lost.map(|name| Finding::new(subject, format!("a formula counts {name}, which nothing fills"))).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn found(sheet: &Json) -> usize {
        unfed("x", Ok(sheet.clone())).len()
    }

    #[test]
    fn a_stat_a_growth_or_a_filled_count_answers() {
        assert_eq!(found(&json!({"a": {"Stacks": "CurrentMana"}})), 0);
        assert_eq!(found(&json!({"growth": [{"name": "Souls"}], "a": [{"Stacks": "Souls"}]})), 0);
        assert_eq!(found(&json!({"a": [{"Gauge": {"name": "Taken"}}, {"Stacks": "Taken"}]})), 0);
        assert_eq!(found(&json!({"a": [{"Store": {"name": "Kept"}}, {"Stacks": "Kept"}]})), 0);
    }

    #[test]
    fn a_name_nothing_feeds_is_reported() {
        assert_eq!(found(&json!({"a": {"Stacks": "BonusMana"}})), 1);
    }
}
