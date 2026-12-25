//! The group an item is listed in.

use std::collections::HashMap;

use lazy_regex::regex;

use crate::model::ClientItem;

fn has_tag(item: &ClientItem, tag: &str) -> bool {
    item.categories.iter().any(|category| category == tag)
}

// None for what is not boots.
fn boots_category(item: &ClientItem, all: &HashMap<u32, ClientItem>) -> Option<&'static str> {
    // Not every boots upgrade carries the Boots tag (Gunmetal Greaves): a pair of finished
    // boots is one tagged as boots and built from something.
    if !has_tag(item, "Boots") {
        let pair = |id: &u32| all.get(id).is_some_and(|part| has_tag(part, "Boots") && !part.from.is_empty());
        return item.from.iter().any(pair).then_some("boots-upgrade");
    }
    Some(match (item.to.is_empty(), item.from.is_empty()) {
        (false, false) => "boots",
        (true, false) => "boots-upgrade",
        (_, true) => "component",
    })
}

fn price_category(item: &ClientItem) -> &'static str {
    if !item.to.is_empty() {
        "component"
    } else if item.price_total >= 2000.0 {
        "legendary"
    } else if item.price_total >= 900.0 {
        "epic"
    } else {
        "component"
    }
}

/// The first rule that matches wins. `all` is every item, to look at what one is built from.
pub fn item_category(item: &ClientItem, all: &HashMap<u32, ClientItem>) -> &'static str {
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
    } else if has_tag(item, "GoldPer") && item.price_total <= 400.0 {
        "support"
    } else if has_tag(item, "Lane") || regex!(r"^Doran's|^Cull$").is_match(name) {
        "starter"
    } else if regex!(r"^Guardian's ").is_match(name) {
        "other"
    } else {
        price_category(item)
    }
}
