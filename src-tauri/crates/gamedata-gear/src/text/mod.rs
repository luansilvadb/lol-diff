//! A tooltip cut into its named effects, each with the numbers it shows.

mod markers;

pub use markers::{markers, plain, value_name, Marker};

use lazy_regex::{regex, regex_captures};

/// One passive or active of a tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub name: String,
    pub active: bool,
    pub body: String,
}

/// The passives' and actives' parts of an item's tooltip; the whole text where it has no parts.
pub fn effects_of(tooltip: &str) -> String {
    let sections: Vec<&str> = regex!(r"(?s)<section>(.*?)</section>")
        .captures_iter(tooltip)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .collect();
    match sections.as_slice() {
        // Requirements, stats, passives, actives, flavour.
        [_, _, passives, actives, ..] => format!("{passives}<br>{actives}"),
        _ => regex!(r"(?s)<stats>.*?</stats>").replace_all(tooltip, "").into_owned(),
    }
}

// A heading opens a line; the same tag in running text only mentions an effect.
fn heading(line: &str) -> Option<(bool, String, String)> {
    let (_, kind, name, rest) = regex_captures!(
        r"^(?:\s|<[^/>][^>]*>|%i:\w+%)*?<(passive|active)>\s*([^<]*?)\s*</(?:passive|active)>(.*)$",
        line
    )?;
    let name = plain(name).trim_end_matches(':').trim().to_string();
    if regex!(r"<(passive|active)>").is_match(line.split(&format!("<{kind}>")).next().unwrap_or_default()) {
        return None;
    }
    (!name.is_empty()).then(|| (kind == "active", name, rest.to_string()))
}

/// The named effects, in order. Text before the first heading goes under `default_name`.
pub fn blocks(effects: &str, default_name: &str) -> Vec<Block> {
    let lines = regex!(r"<br\s*/?>|<li>|\n").split(effects);
    let mut blocks = vec![Block { name: default_name.to_string(), active: false, body: String::new() }];
    for line in lines {
        match heading(line) {
            Some((active, name, rest)) => blocks.push(Block { name, active, body: rest }),
            None => {
                if let Some(last) = blocks.last_mut() {
                    last.body.push('\n');
                    last.body.push_str(line);
                }
            }
        }
    }
    // Rules and flavour before the first heading say nothing an effect does.
    let aside = regex!(r"(?s)<(rules|flavorText)>.*?</(rules|flavorText)>");
    blocks.retain(|block| !plain(&aside.replace_all(&block.body, "")).trim().is_empty() || block.name != default_name);
    blocks
}
