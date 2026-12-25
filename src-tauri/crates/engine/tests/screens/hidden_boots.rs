//! Boots in the slot the game does not report (the app's BootsTracker follows them).

use engine::{finished_boots, next_purchase, Boots, HiddenBoots, ItemIds};
use serde_json::{json, Value};

use crate::common::{build, db, id, parse};

#[test]
fn the_finished_boots_are_those_past_plain_boots() {
    let db = db();
    let finished = finished_boots(&db);
    assert!(finished.contains(&id(&db, "Berserker's Greaves")));
    assert!(finished.contains(&id(&db, "Sorcerer's Shoes")));
    assert!(!finished.contains(&id(&db, "Boots")));
}

#[test]
fn hidden_boots_are_not_recommended_again_and_take_no_inventory_slot() {
    let db = db();
    let legendaries: Vec<u32> = db.items().iter().filter(|item| item.category == "legendary").take(6).map(|item| item.id).collect();
    let boots: Boots = parse(json!({ "id": id(&db, "Sorcerer's Shoes"), "upgrade": Value::Null, "reason": "" }));
    let held = |count: usize| -> ItemIds { legendaries[..count].iter().map(|&id| Some(f64::from(id))).collect() };
    let finished: HiddenBoots = parse(json!({ "id": Value::Null, "finished": true }));
    let next = next_purchase(&db, &legendaries[..5], Some(&boots), &held(2), None, Some(&finished)).unwrap();
    assert_eq!(next.map(|next| next.id), Some(legendaries[2]));
    // Plain hidden boots: the upgrade is planned from them, even with six visible items.
    let plain: HiddenBoots = parse(json!({ "id": 2422, "finished": false }));
    let next = next_purchase(&db, &legendaries[..5], Some(&boots), &held(6), None, Some(&plain)).unwrap().unwrap();
    assert_eq!(next.id, boots.id);
    assert!(next.parts.iter().any(|part| part.owned));
}

#[test]
fn boots_in_the_extra_slot_leave_room_for_a_sixth_item_in_the_build() {
    let db = db();
    let asked = json!({ "championId": "Jinx", "role": "BOTTOM", "ownedItems": [] });
    assert_eq!(build(&db, asked.clone()).full.len(), 5);
    let mut with_boots = asked;
    with_boots["hiddenBoots"] = json!({ "id": id(&db, "Berserker's Greaves"), "finished": true });
    let made = build(&db, with_boots);
    assert_eq!((made.full.len(), made.order.len()), (6, 7));
    let next = made.next.value().map(|next| next.id);
    assert_ne!(next, made.boots.as_ref().map(|boots| boots.id));
}
