//! The group an item is listed in.

use gamedata::{GoldValue, OrderedMap};
use lazy_regex::regex;

use crate::model::DdItem;

/// NaN when there is none, so every comparison with it is false.
pub(super) fn gold_total(gold: &OrderedMap<GoldValue>) -> f64 {
    match gold.get("total") {
        Some(GoldValue::Amount(total)) => *total,
        _ => f64::NAN,
    }
}

fn has_tag(item: &DdItem, tag: &str) -> bool {
    item.tags.iter().flatten().any(|t| t == tag)
}

// None for what is not boots. An empty `into` or `from` list still counts as one.
fn boots_category(item: &DdItem, all: &OrderedMap<DdItem>) -> Option<&'static str> {
    // Not every boots upgrade carries the Boots tag (Gunmetal Greaves): a pair of finished
    // boots is one tagged as boots and built from something.
    if !has_tag(item, "Boots") {
        let pair = |id: &String| all.get(id).is_some_and(|part| has_tag(part, "Boots") && part.from.is_some());
        return item.from.iter().flatten().any(pair).then_some("boots-upgrade");
    }
    Some(match (&item.into, &item.from) {
        (Some(_), Some(_)) => "boots",
        (None, Some(_)) => "boots-upgrade",
        (_, None) => "component",
    })
}

fn price_category(item: &DdItem) -> &'static str {
    let total = gold_total(&item.gold);
    if item.into.is_some() {
        "component"
    } else if total >= 2000.0 {
        "legendary"
    } else if total >= 900.0 {
        "epic"
    } else {
        "component"
    }
}

/// The first rule that matches wins.
pub fn item_category(item: &DdItem, all: &OrderedMap<DdItem>) -> &'static str {
    let name = item.name.as_str();
    if has_tag(item, "Trinket") {
        return "trinket";
    }
    if has_tag(item, "Consumable") {
        return "consumable";
    }
    if let Some(boots) = boots_category(item, all) {
        return boots;
    }
    if regex!(r"Pup|Hatchling|Seedling").is_match(name) {
        "jungle"
    } else if has_tag(item, "GoldPer") && gold_total(&item.gold) <= 400.0 {
        "support"
    } else if has_tag(item, "Lane") || regex!(r"^Doran's|^Cull$").is_match(name) {
        "starter"
    } else if regex!(r"^Guardian's ").is_match(name) {
        "other"
    } else {
        price_category(item)
    }
}
