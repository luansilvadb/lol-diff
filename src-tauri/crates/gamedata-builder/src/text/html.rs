//! Data Dragon descriptions as the markup the app shows, or as plain text.

use lazy_regex::{regex, Captures};

use crate::js;

const ALLOWED_TAGS: [&str; 28] = [
    "br",
    "stats",
    "attention",
    "passive",
    "active",
    "rarityMythic",
    "rarityLegendary",
    "physicalDamage",
    "magicDamage",
    "trueDamage",
    "healing",
    "shield",
    "keyword",
    "status",
    "speed",
    "OnHit",
    "scaleArmor",
    "scaleMR",
    "scaleHealth",
    "scaleAD",
    "scaleAP",
    "scaleMana",
    "buffedStat",
    "nerfedStat",
    "li",
    "rules",
    "flavorText",
    "mainText",
];

/// Keeps the known description tags, without attributes, and drops the placeholders.
pub fn sanitize_html(html: &str) -> String {
    let tagged = regex!(r"<(/?)([a-zA-Z]+)[^>]*>").replace_all(html, |tag: &Captures| {
        let name = &tag[2];
        if ALLOWED_TAGS.contains(&name) {
            format!("<{}{}>", &tag[1], name.to_ascii_lowercase())
        } else {
            String::new()
        }
    });
    regex!(r"\{\{[^}]*\}\}").replace_all(&tagged, "").into_owned()
}

/// No tags: line breaks are kept and placeholders show as "?".
pub fn plain(html: &str) -> String {
    let text = regex!(r"<[bB][rR][\s\x{FEFF}--\x{85}]*/?>").replace_all(html, "\n");
    let text = regex!(r"<[^>]+>").replace_all(&text, "");
    let text = regex!(r"\{\{[^}]*\}\}").replace_all(&text, "?");
    js::trim(&text).to_string()
}
