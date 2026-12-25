//! What a record says about buying an item: price, recipe, and what cannot be owned with it.

use gamedata::gear::{Category, Limit};
use serde_json::Value as Json;

use crate::sources::Sources;

/// The record named `key`, whether the file kept the name or only its hash.
fn record<'a>(items: &'a Json, key: &str) -> Option<&'a Json> {
    items.get(key).or_else(|| items.get(crate::record::hashed(key)))
}

pub fn id_of(link: &str) -> Option<u32> {
    link.strip_prefix("Items/")?.parse().ok()
}

pub fn ids(node: &Json, field: &str) -> Vec<u32> {
    let links = node.get(field).and_then(Json::as_array);
    links.into_iter().flatten().filter_map(Json::as_str).filter_map(id_of).collect()
}

/// The groups that cap how many of their items one inventory holds.
pub fn limits(items: &Json, node: &Json) -> Vec<Limit> {
    let groups = node.get("mItemGroups").and_then(Json::as_array);
    let mut limits = Vec::new();
    for key in groups.into_iter().flatten().filter_map(Json::as_str) {
        let Some(group) = record(items, key) else { continue };
        let Some(max) = group.get("mMaxGroupOwnable").and_then(Json::as_u64) else { continue };
        let name = key.strip_prefix("Items/ItemGroups/").map(str::to_string);
        let name = name.or_else(|| group.get("mItemGroupID").and_then(Json::as_str).map(str::to_string));
        let max = u8::try_from(max).unwrap_or(u8::MAX);
        limits.push(Limit { group: name.unwrap_or_else(|| key.to_string()), max });
    }
    limits.sort_by(|a, b| a.group.cmp(&b.group));
    limits
}

pub fn ranged_only(node: &Json) -> bool {
    let needs = node.get("mRequiredPurchaseIdentities").and_then(Json::as_array);
    needs.into_iter().flatten().any(|need| need.as_str() == Some("Ranged"))
}

/// The cast range of the spell behind an item's active. Only asked for by actives that are aimed
/// at one unit: the others hold a figure that stands for nothing.
pub fn aimed(sources: &Sources, id: u32, node: &Json) -> Option<f64> {
    let name = node.get("spellName").and_then(Json::as_str)?;
    let places = [
        (&sources.shared, format!("Shared/Spells/{name}")),
        (&sources.items, format!("Items/Spells/{name}")),
        (&sources.items, format!("Items/{id}/Spells/{name}")),
    ];
    let spell = places.iter().find_map(|(bin, key)| bin.get(key))?;
    spell.pointer("/mSpell/castRange/0").and_then(Json::as_f64)
}

pub fn category(app: &str) -> Option<Category> {
    Some(match app {
        "component" => Category::Component,
        "starter" => Category::Starter,
        "consumable" => Category::Consumable,
        "boots" => Category::Boots,
        "boots-upgrade" => Category::BootsUpgrade,
        "epic" => Category::Epic,
        "legendary" => Category::Legendary,
        "support" => Category::Support,
        "jungle" => Category::Jungle,
        "trinket" => Category::Trinket,
        _ => return None,
    })
}

/// The items that only exist as another one grown: `(item, the one it grows from)`.
pub fn transformations(items: &Json, owned: &[u32]) -> Vec<(u32, u32)> {
    let mut found: Vec<(u32, u32)> = Vec::new();
    let mut sources: Vec<u32> = owned.to_vec();
    loop {
        let before = found.len();
        for (key, node) in items.as_object().into_iter().flatten() {
            let (Some(id), Some(from)) = (id_of(key), node.get("specialRecipe").and_then(Json::as_u64)) else {
                continue;
            };
            let from = u32::try_from(from).unwrap_or(0);
            // Other modes keep copies under longer numbers.
            if id < 10_000 && sources.contains(&from) && !sources.contains(&id) {
                found.push((id, from));
                sources.push(id);
            }
        }
        if found.len() == before {
            found.sort_unstable();
            return found;
        }
    }
}
