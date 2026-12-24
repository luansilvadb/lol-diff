//! Item records: the order of the list and the categories.

mod common;

use gamedata_builder::assemble::{item_category, items};
use serde_json::json;

use common::*;

#[test]
fn items_of_one_price_stay_in_the_numeric_order_of_their_ids() {
    // Listed out of order on purpose.
    let all = ["3000", "200", "1001"].map(|id| (id.to_string(), parsed_item(item()))).into_iter().collect();
    let ids: Vec<u32> = items(&all, &Default::default()).unwrap().iter().map(|item| item.id).collect();
    assert_eq!(ids, [200, 1001, 3000]);
}

#[test]
fn an_empty_build_list_still_counts_and_boots_are_told_by_their_parts() {
    let pair = json!({ "name": "Greaves", "tags": ["Boots"], "from": ["1001"], "gold": { "total": 1100 } });
    let upgrade = json!({ "name": "Gunmetal", "tags": [], "from": ["3006"], "gold": { "total": 1600 } });
    let empty_into = json!({ "name": "Cap", "into": [], "gold": { "total": 3000 } });
    let all = [("1001", item()), ("3006", pair), ("3170", upgrade), ("9999", empty_into)];
    let all = all.map(|(id, value)| (id.to_string(), parsed_item(value))).into_iter().collect::<gamedata::OrderedMap<_>>();
    let categories: Vec<_> = all.values().map(|item| item_category(item, &all)).collect();
    assert_eq!(categories, ["component", "boots-upgrade", "boots-upgrade", "component"]);
}
