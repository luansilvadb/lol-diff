//! The pick rates of each position, read out of the client's statistics script. The script is
//! minified JavaScript that changes with every build of the client; only the data handed to
//! `JSON.parse` is looked for, and whatever stands around it is ignored.

use std::collections::HashMap;

use gamedata::OrderedMap;
use serde_json::Value;

/// In the order the database lists them.
const POSITIONS: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

// The text of the string literal `rest` starts with. A `\` before a quote or another `\` is the
// literal's own; any other escape is left for the JSON reader, which knows the same ones.
fn literal(rest: &str) -> Option<String> {
    let mut chars = rest.trim_start().chars();
    let quote = chars.next().filter(|c| matches!(c, '\'' | '"' | '`'))?;
    let mut out = String::new();
    loop {
        match chars.next()? {
            c if c == quote => return Some(out),
            '\\' => {
                let escaped = chars.next()?;
                if !matches!(escaped, '\'' | '"' | '`' | '\\') {
                    out.push('\\');
                }
                out.push(escaped);
            }
            c => out.push(c),
        }
    }
}

// Every object the script parses that has one of the positions.
fn candidates(script: &str) -> impl Iterator<Item = HashMap<String, Value>> + '_ {
    const CALL: &str = "JSON.parse(";
    script
        .match_indices(CALL)
        .filter_map(|(at, _)| serde_json::from_str::<HashMap<String, Value>>(&literal(&script[at + CALL.len()..])?).ok())
        .filter(|object| POSITIONS.iter().any(|position| object.contains_key(*position)))
}

/// Per champion key, the share of each position's picks in percent. The script gives fractions of
/// the picks of a position; a champion it does not list in a position has 0 there.
pub(super) fn position_rates(script: &str) -> Result<HashMap<String, OrderedMap<f64>>, String> {
    let lacking = |object: &HashMap<String, Value>| {
        let lacking: Vec<&str> = POSITIONS.into_iter().filter(|position| !object.contains_key(*position)).collect();
        lacking
    };
    // Should the script parse several such objects, the main queue's lists the most.
    let size = |object: &HashMap<String, Value>| -> usize {
        object.values().filter_map(Value::as_object).map(serde_json::Map::len).sum()
    };
    let (complete, partial): (Vec<_>, Vec<_>) = candidates(script).partition(|object| lacking(object).is_empty());
    let Some(mut object) = complete.into_iter().max_by_key(size) else {
        return Err(match partial.first() {
            Some(object) => format!("the play rates lack the positions {}", lacking(object).join(", ")),
            None => "no JSON.parse object with the play rates of the positions".into(),
        });
    };
    let mut rates: HashMap<String, OrderedMap<f64>> = HashMap::new();
    for position in POSITIONS {
        let shares: HashMap<String, f64> = serde_json::from_value(object.remove(position).unwrap_or_default())
            .map_err(|e| format!("{position}: {e}"))?;
        for (key, share) in shares {
            // Anything above 1 means the unit changed, and the numbers would be 100 times off.
            if !(0.0..=1.0).contains(&share) {
                return Err(format!("{position}: the rate of champion {key} is {share}, not a fraction"));
            }
            let empty = || POSITIONS.map(|position| (position.to_string(), 0.0)).into_iter().collect();
            rates.entry(key).or_insert_with(empty).insert(position.to_string(), share * 100.0);
        }
    }
    Ok(rates)
}
