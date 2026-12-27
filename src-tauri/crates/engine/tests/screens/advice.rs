//! What the summary suggests and the two options beside it.

use engine::screens::{advice, option_for, reasons_for, AdviceState, ItemOption};
use engine::TextKey;

use crate::common::db;
use crate::model::{ids, me, model};

fn listed(options: &[ItemOption]) -> Vec<u32> {
    options.iter().map(|option| option.id).collect()
}

#[test]
fn an_option_is_priced_against_the_inventory_and_offers_the_biggest_part_affordable() {
    let db = db();
    let zhonya = ids(&db).zhonya;
    let option = option_for(&db, &me(1300.0, &[]), &model(&db, &[], Some(zhonya)).build, zhonya).unwrap();
    assert_eq!(option.missing, option.cost - 1300.0);
    assert!(option.buy.is_some_and(|buy| buy.cost <= 1300.0));
    assert_eq!(option.reasons, [TextKey::new("build.armor".to_string())]);
}

#[test]
fn an_item_without_a_reason_is_told_by_what_it_gives() {
    let db = db();
    let why = reasons_for(&db, &model(&db, &[], None).build, ids(&db).void);
    assert!(why.reasons.is_empty());
    assert!(why.stats.iter().any(|stat| stat == "ap"));
}

#[test]
fn before_the_first_item_the_options_are_what_comes_after_the_starters() {
    let db = db();
    let ids = ids(&db);
    let answer = advice(&db, &me(0.0, &[]), &model(&db, &[], Some(ids.zhonya)), true).unwrap();
    assert_eq!(answer.state, AdviceState::Starters);
    assert!(answer.main.is_none());
    assert_eq!(listed(&answer.others), [ids.luden, ids.boots]);
}

#[test]
fn the_suggestion_comes_with_the_next_of_the_order_and_one_that_fits_the_match() {
    let db = db();
    let ids = ids(&db);
    let answer = advice(&db, &me(100.0, &[]), &model(&db, &[], Some(ids.zhonya)), false).unwrap();
    assert_eq!(answer.state, AdviceState::Item);
    assert_eq!(answer.main.map(|main| main.id), Some(ids.zhonya));
    assert_eq!(listed(&answer.others), [ids.luden, ids.heart]);
}

#[test]
fn with_nothing_left_in_the_order_only_the_situational_items_remain() {
    let db = db();
    let ids = ids(&db);
    let done = model(&db, &[ids.luden, ids.boots, ids.zhonya, ids.void], None);
    let answer = advice(&db, &me(0.0, &[]), &done, false).unwrap();
    assert_eq!(answer.state, AdviceState::Done);
    assert!(answer.main.is_none());
    assert_eq!(listed(&answer.others), [ids.heart]);
}

#[test]
fn boots_that_are_not_sold_yet_leave_their_place_to_the_next_option() {
    let db = db();
    let ids = ids(&db);
    let others = |boots_wait: bool, next: Option<u32>, starting: bool| {
        let mut waiting = model(&db, &[], next);
        waiting.boots_wait = boots_wait;
        listed(&advice(&db, &me(1300.0, &[]), &waiting, starting).unwrap().others)
    };
    assert_eq!(others(false, Some(ids.luden), false), [ids.boots, ids.heart]);
    assert_eq!(others(true, Some(ids.luden), false), [ids.zhonya, ids.heart]);
    assert_eq!(others(true, None, true), [ids.luden, ids.zhonya]);
}
