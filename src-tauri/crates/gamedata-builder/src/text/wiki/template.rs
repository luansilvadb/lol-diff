//! `{{name|a|b|key=value}}`: positional arguments, and `key=value` ones as options.

use std::collections::HashMap;

use lazy_regex::regex;

use super::math::range;
use crate::js;

/// The text of one template, given what stands between its braces.
pub(super) fn expand(body: &str) -> String {
    let option = regex!(r"(?-u)^(?u:[\s\x{FEFF}--\x{85}])*([a-z][a-z0-9 ]*)=((?u:[^\n\r\x{2028}\x{2029}])*)$"i);
    let mut parts = body.split('|');
    let name = js::trim(parts.next().unwrap_or_default()).to_lowercase();
    let mut pos: Vec<&str> = Vec::new();
    let mut options: HashMap<&str, &str> = HashMap::new();
    for part in parts {
        match option.captures(part).and_then(|c| Some((c.get(1)?, c.get(2)?))) {
            Some((key, value)) => {
                options.insert(js::trim(key.as_str()), js::trim(value.as_str()));
            }
            None => pos.push(js::trim(part)),
        }
    }
    let first = pos.first().copied().unwrap_or_default();
    match name.as_str() {
        // Melee / ranged values.
        "rd" => match pos.get(1) {
            Some(ranged) => format!("{} (melee) / {} (ranged)", range(first), range(ranged)),
            None => range(first),
        },
        // A value growing with the level or with something else (type), optional unit (key).
        "pp" => {
            let value = pos.iter().copied().find(|p| p.bytes().any(|b| b.is_ascii_digit())).unwrap_or(first);
            let unit = options.get("key").copied().unwrap_or_default();
            let kind = options.get("type").filter(|kind| !kind.is_empty()).map(|kind| format!(" {kind}"));
            format!("{}{unit}{}", range(value), kind.unwrap_or_default())
        }
        // Links to champions, items, abilities, units and tips: the visible name.
        "ai" | "ii" | "ci" | "cai" | "si" | "ui" | "bi" | "ri" | "sti" | "tip" => {
            pos.last().copied().filter(|last| !last.is_empty()).unwrap_or(first).to_string()
        }
        // Styling and tooltip variants: the first argument is the one shown.
        _ => format!(" {first} "),
    }
}
