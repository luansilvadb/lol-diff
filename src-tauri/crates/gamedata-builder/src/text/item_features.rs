//! Stats, effect flags and passive names of an item, read from the shop's description of it.

use gamedata::{ItemFeatures, OrderedMap};
use lazy_regex::regex;

use super::item_rules::item_rules;
use super::{plain, tidy};
use crate::js;
use crate::model::ClientItem;

fn stat_key(name: &str, percent: bool) -> Option<&'static str> {
    Some(match name {
        "move speed" if percent => "msPct",
        "move speed" => "ms",
        "magic penetration" if percent => "magicPen",
        "magic penetration" => "magicPenFlat",
        "attack damage" => "ad",
        "ability power" => "ap",
        "armor" => "armor",
        "magic resist" => "mr",
        "health" => "hp",
        "attack speed" => "as",
        "critical strike chance" => "crit",
        "ability haste" => "haste",
        "lethality" => "lethality",
        "armor penetration" => "armorPen",
        "life steal" => "lifesteal",
        "omnivamp" => "omnivamp",
        "mana" => "mana",
        "base mana regen" => "manaRegen",
        "base health regen" => "hpRegen",
        "heal and shield power" => "hsp",
        "tenacity" => "tenacity",
        "slow resist" => "slowResist",
        "critical strike damage" => "critDmg",
        _ => return None,
    })
}

fn stats_of(description: &str) -> OrderedMap<f64> {
    let block = regex!(r"<stats>((?s:.*?))</stats>").captures(description).and_then(|c| c.get(1));
    let mut stats = OrderedMap::new();
    for line in regex!(r"<[bB][rR][\s\x{FEFF}--\x{85}]*/?>").split(block.map_or("", |m| m.as_str())) {
        let line = plain(line);
        let pattern = regex!(r"^([0-9.]+)(%?)[\s\x{FEFF}--\x{85}]+([^\n\r\x{2028}\x{2029}]+)$");
        let Some(found) = pattern.captures(&line) else { continue };
        let name = found[3].to_lowercase();
        if let Some(key) = stat_key(js::trim(&name), !found[2].is_empty()) {
            stats.insert(key.to_string(), js::parse_number(&found[1]));
        }
    }
    stats
}

/// Riot's own stats and texts: the effect numbers come later, from the game's files.
pub fn item_features(item: &ClientItem) -> ItemFeatures {
    let description = &tidy(&item.description);
    let passive_text = regex!(r"<stats>(?s:.*?)</stats>").replace(description, "");
    let mut flags: OrderedMap<bool> = item_rules()
        .iter()
        .filter(|(_, rule)| rule.is_match(&passive_text))
        .map(|(name, _)| (name.to_string(), true))
        .collect();
    if item.categories.iter().any(|category| category == "OnHit") {
        flags.insert("onHit".into(), true);
    }
    // The TypeScript closes the tag it opened with a backreference, which the regex crate lacks:
    // the two tags are written out instead.
    let passives = regex!(r"<passive>([^<]+)</passive>|<active>([^<]+)</active>")
        .captures_iter(&passive_text)
        .filter_map(|c| c.get(1).or_else(|| c.get(2)))
        .map(|name| js::trim(name.as_str()).to_string())
        .collect();
    ItemFeatures { stats: stats_of(description), flags, passives, values: None }
}
