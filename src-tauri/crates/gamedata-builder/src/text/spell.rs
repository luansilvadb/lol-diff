//! The figures and the level-up rows of a spell.

use lazy_regex::{regex, Captures};

use crate::js;
use crate::model::{LevelRow, StringTable};

/// One value per rank, as "12/10/8", or the value alone when every rank is alike. The client
/// pads the list with further ranks. A negative value is the game's "none", written as 0.
pub fn by_rank(values: &[f64], ranks: u32) -> String {
    let number = |value: &f64| {
        // The game holds f32: the shortest digits of that are the number it means.
        let value = (value.max(0.0) as f32).to_string().parse().unwrap_or(*value);
        js::number_to_string(value)
    };
    let mut all: Vec<String> = values.iter().take(ranks as usize).map(number).collect();
    if all.windows(2).all(|pair| pair[0] == pair[1]) {
        all.truncate(1);
    }
    all.join("/")
}

/// The strings of the usual row kinds; another kind is named `spell_listtype_<kind>`.
const KINDS: [(&str, &str); 5] = [
    ("cost", "spell_listtype_cost"),
    ("basecost", "spell_listtype_cost"),
    ("cooldown", "spell_listtype_cooldown"),
    ("ammorechargetime", "spell_listtype_rechargetime"),
    ("castrange", "spell_listtype_range"),
];
/// Strings a record names that the table lists by the hash of the name.
const UNNAMED: [(&str, &str); 1] = [("spell_listtype_hecarimw: resist amount", "{2d503eb14e}")];
/// How deep a string may refer to another.
const DEPTH: u32 = 3;

fn text(strings: &StringTable, key: &str, depth: u32) -> Option<String> {
    let key = key.to_lowercase();
    let unnamed = || UNNAMED.iter().find(|(name, _)| *name == key).and_then(|(_, hash)| strings.get(hash));
    let value = strings.get(&key).or_else(unnamed)?;
    let refers = regex!(r"\{\{\s*([^{}]+?)\s*\}\}");
    let resolve = |found: &Captures| {
        let inner = (depth < DEPTH).then(|| text(strings, &found[1], depth + 1)).flatten();
        inner.unwrap_or_else(|| found[0].to_string())
    };
    Some(refers.replace_all(value, resolve).into_owned())
}

/// The names of what the spell gains with each rank. `missing` gets the strings the table lacks,
/// whose rows are left out.
pub fn level_labels(rows: &[LevelRow], strings: &StringTable, missing: &mut Vec<String>) -> Vec<String> {
    let placeholder = regex!(r"@[^@]+@[\s\x{FEFF}--\x{85}]*");
    let mut labels = Vec::new();
    for row in rows {
        let kind = row.kind.to_lowercase();
        let usual = || KINDS.iter().find(|(name, _)| *name == kind).map(|(_, key)| (*key).to_string());
        let key = row.name_override.clone().or_else(usual).unwrap_or_else(|| format!("spell_listtype_{kind}"));
        match text(strings, &key, 0) {
            Some(label) => labels.push(js::trim(&placeholder.replace_all(&label, "")).to_string()),
            None => missing.push(key),
        }
    }
    labels
}
