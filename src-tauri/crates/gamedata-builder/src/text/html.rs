//! The client's descriptions as the markup the app shows, or as plain text.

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

/// The client's item descriptions are padded: after a line break, before a figure and inside
/// parentheses. Two spaces between words stay: they mark a value the shop left out, which the
/// app looks for to hide what is said about it.
pub fn tidy(html: &str) -> String {
    let unpadded = regex!(r"(<br>|<attention>|\() +").replace_all(html, "$1");
    regex!(r"  +([<(0-9])").replace_all(&unpadded, " $1").into_owned()
}

/// No tags: line breaks are kept and placeholders show as "?". The icons of the game's texts go:
/// they only decorate the words after them.
pub fn plain(html: &str) -> String {
    let text = regex!(r"[ \t]*%i:\w+%").replace_all(html, "");
    let text = regex!(r"<[bB][rR][\s\x{FEFF}--\x{85}]*/?>").replace_all(&text, "\n");
    let text = regex!(r"<[^>]+>").replace_all(&text, "");
    let text = regex!(r"\{\{[^}]*\}\}").replace_all(&text, "?");
    js::trim(&text).to_string()
}
