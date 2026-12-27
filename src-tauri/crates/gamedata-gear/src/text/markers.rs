//! The `@Name@` places of a tooltip, with the tag that says what each number means.

use lazy_regex::regex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Marker {
    /// Lower-case name, without the display's multiplier or precision.
    pub name: String,
    /// The innermost meaningful tag around it: "magicdamage", "healing", "shield", "speed"...
    pub tag: Option<String>,
}

/// The text without tags and icons.
pub fn plain(text: &str) -> String {
    let bare = regex!(r"<[^>]*>|%i:\w+%").replace_all(text, " ");
    regex!(r"[ \t]+").replace_all(&bare, " ").trim().to_string()
}

/// The name a marker holds, without the display-only suffixes: `@X*100@`, `@X.0@`, `@X.0*100@`.
pub fn value_name(raw: &str) -> String {
    let bare = regex!(r"(\.-?\d+)?(\*-?[\d.]+)?$").replace(raw, "");
    bare.to_lowercase()
}

const SHAPING: [&str; 9] =
    ["font", "b", "i", "br", "attention", "rules", "nobr", "span", "lol-uikit-tooltipped-keyword"];

/// Runtime counters (`@f1@`), which no record holds, are left out.
pub fn markers(text: &str) -> Vec<Marker> {
    let mut tags: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for piece in regex!(r"<(/?)([a-zA-Z][\w-]*)[^>]*>|@([^@\s]+)@").captures_iter(text) {
        if let Some(raw) = piece.get(3) {
            let name = value_name(raw.as_str());
            if !regex!(r"^f\d+$").is_match(&name) {
                found.push(Marker { name, tag: tags.last().cloned() });
            }
            continue;
        }
        let tag = piece.get(2).map_or_else(String::new, |m| m.as_str().to_lowercase());
        if SHAPING.contains(&tag.as_str()) {
            continue;
        }
        let closing = piece.get(1).is_some_and(|m| !m.as_str().is_empty());
        if closing {
            if let Some(at) = tags.iter().rposition(|open| *open == tag) {
                tags.truncate(at);
            }
        } else {
            tags.push(tag);
        }
    }
    found
}
