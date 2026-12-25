//! The game names a champion's stacks by a hash; the sheet calls them what the piece calls them.

use gamedata::kit::{Ability, Mechanic};
use serde_json::Value as Json;

fn walk(value: &mut Json, from: &str, to: &str) {
    match value {
        Json::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                if key == "Stacks" && field.as_str() == Some(from) {
                    *field = Json::String(to.to_string());
                } else {
                    walk(field, from, to);
                }
            }
        }
        Json::Array(items) => items.iter_mut().for_each(|item| walk(item, from, to)),
        _ => {}
    }
}

// Formulas sit in many places; going through their written form reaches every one of them.
macro_rules! renamed {
    ($list:expr, $from:expr, $to:expr) => {
        let mut written = serde_json::to_value(&*$list).map_err(|e| e.to_string())?;
        walk(&mut written, $from, $to);
        *$list = serde_json::from_value(written).map_err(|e| e.to_string())?;
    };
}

pub fn rename(abilities: &mut Vec<Ability>, mechanics: &mut Vec<Mechanic>, from: &str, to: &str) -> Result<(), String> {
    renamed!(abilities, from, to);
    renamed!(mechanics, from, to);
    Ok(())
}
