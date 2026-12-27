//! What to buy now: the part of the path that helps most, never one off it, or nothing yet.

mod common;

use advisor::{advise, explain, Catalog, Owned, Previous};
use common::*;
use gamedata::gear::{Category, ItemSheet};

const SHARP: u32 = 10;
const DULL: u32 = 11;
const STRAY: u32 = 12;

fn shelf() -> Catalog {
    catalog(vec![
        part(SHARP, 900),
        part(DULL, 900),
        part(STRAY, 300),
        made(1, 3000, &[(SHARP, 900), (DULL, 900)]),
        made(2, 3000, &[(STRAY, 300)]),
    ])
}

#[test]
fn the_part_that_helps_most_is_bought_first() {
    let judge = sum(&[(1, 10.0), (2, 1.0), (SHARP, 3.0), (DULL, 0.5), (STRAY, 2.5)]);
    let advice = advise(&shelf(), &judge, &request(6.0, 1000.0, 1.0), &config());
    assert_eq!(advice.order[0], 1);
    // The stray part is strong, but belongs to the second item: it would delay the first.
    assert_eq!(advice.shop.buy, [SHARP], "{:?}", advice.shop);
    assert!(!advice.shop.save);
    assert!((advice.shop.left - 100.0).abs() < 1e-9);
}

#[test]
fn a_whole_item_is_taken_when_the_gold_is_there() {
    let judge = sum(&[(1, 10.0), (2, 1.0), (SHARP, 3.0)]);
    let advice = advise(&shelf(), &judge, &request(14.0, 3100.0, 1.0), &config());
    assert_eq!(advice.shop.buy, [1], "{:?}", advice.shop);
}

#[test]
fn with_too_little_gold_the_answer_is_to_keep_it() {
    let judge = sum(&[(1, 10.0), (2, 1.0)]);
    let advice = advise(&shelf(), &judge, &request(6.0, 250.0, 1.0), &config());
    assert!(
        advice.shop.save && advice.shop.buy.is_empty(),
        "{:?}",
        advice.shop
    );
    assert!((advice.shop.left - 250.0).abs() < 1e-9);
}

#[test]
fn more_gold_only_adds_to_the_list_of_the_same_item() {
    let sharper = sum(&[(1, 10.0), (2, 1.0), (SHARP, 3.0), (DULL, 0.5)]);
    let duller = sum(&[(1, 10.0), (2, 1.0), (SHARP, 0.5), (DULL, 3.0)]);
    let mut asked = request(6.0, 900.0, 1.0);
    let first = advise(&shelf(), &sharper, &asked, &config());
    assert_eq!(first.shop.buy, [SHARP]);
    asked.previous = Some(first.previous);
    for (gold, list) in [
        (1000.0, vec![SHARP]),
        (1800.0, vec![SHARP, DULL]),
        (2900.0, vec![SHARP, DULL]),
        (3000.0, vec![1]),
    ] {
        asked.player.gold = gold;
        let next = advise(&shelf(), &duller, &asked, &config());
        assert_eq!(next.shop.buy, list, "{gold}");
        asked.previous = Some(next.previous);
    }
}

#[test]
fn nothing_is_bought_ahead_for_a_later_item() {
    let judge = sum(&[(1, 10.0), (2, 1.0), (SHARP, 3.0), (STRAY, 2.5)]);
    let advice = advise(&shelf(), &judge, &request(6.0, 800.0, 1.0), &config());
    assert_eq!(advice.order[0], 1);
    assert!(advice.shop.save, "{:?}", advice.shop);
}

#[test]
fn parts_already_held_make_the_item_cheaper() {
    let judge = sum(&[(1, 10.0), (2, 1.0)]);
    let mut asked = request(12.0, 2100.0, 1.0);
    asked.player.owned.push(Owned {
        id: SHARP,
        since: 9.0,
    });
    let advice = advise(&shelf(), &judge, &asked, &config());
    assert_eq!(advice.shop.buy, [1], "{:?}", advice.shop);
}

#[test]
fn the_explanation_tells_the_value_minute_by_minute() {
    let judge = sum(&[(1, 10.0), (2, 4.0)]);
    let told = explain(&shelf(), &judge, &request(6.0, 0.0, 1.0), &config());
    assert_eq!(told.order, [1, 2]);
    let (second, behind) = told.runner_up.clone().expect("there is another order");
    assert_eq!(second, [2, 1]);
    assert!(behind > 0.0);
    let share: f64 = told.rows.iter().map(|row| row.weight).sum();
    assert!((share - 1.0).abs() < 1e-9);
    assert!(told.to_string().contains("order [1, 2]"));
}

/// Three items, each with a part of its own ten times its number.
fn three(boots: Vec<ItemSheet>) -> Catalog {
    let mut sheets = boots;
    sheets.extend([10, 20, 30].map(|id| part(id, 900)));
    sheets.extend([1, 2, 3].map(|id| made(id, 3000, &[(id * 10, 900)])));
    catalog(sheets)
}

#[test]
fn what_the_list_has_of_the_second_item_stays_when_a_tower_falls() {
    let shelf = three(Vec::new());
    let before = sum(&[(1, 12.0), (2, 9.0), (3, 5.0)]);
    let first = advise(&shelf, &before, &request(9.0, 4000.0, 1.0), &config());
    assert_eq!(
        (&first.order[..2], &first.shop.buy[..]),
        (&[1, 2][..], &[1, 20][..])
    );
    let mut asked = request(9.5, 4100.0, 1.0);
    asked.previous = Some(first.previous);
    asked.situation.towers_down = 1;
    let after = sum(&[(1, 12.0), (2, 4.0), (3, 25.0)]);
    assert_eq!(advise(&shelf, &after, &asked, &config()).shop.buy, [1, 20]);
}

#[test]
fn the_basic_pair_on_the_list_stays_when_the_same_next_item_is_found_again() {
    let mut asked = request(9.0, 950.0, 1.0);
    asked.previous = Some(Previous {
        order: vec![BOOTS, 1, 3001, 2, 3],
        buy: vec![BOOTS],
        minute: 8.5,
        ..Previous::default()
    });
    asked.situation.enemy_items = 1;
    let judge = sum(&[(1, 25.0), (2, 9.0), (3, 5.0), (10, 6.0), (BOOTS, -1.0)]);
    let shelf = three(vec![basic_boots(), boots(3001)]);
    let answer = advise(&shelf, &judge, &asked, &config());
    assert_eq!(answer.order[..2], [BOOTS, 1]);
    assert_eq!(answer.shop.buy, [BOOTS]);
}

#[test]
fn what_is_inside_of_a_bigger_part_just_bought_is_not_on_the_list_again() {
    let shelf = catalog(vec![
        part(10, 300),
        part(11, 300),
        ItemSheet {
            category: Category::Component,
            ..made(12, 800, &[(10, 300), (11, 300)])
        },
        made(1, 3000, &[(12, 800)]),
    ]);
    let judge = sum(&[(1, 10.0), (10, 1.0), (11, 1.0), (12, 3.0)]);
    let first = advise(&shelf, &judge, &request(9.0, 700.0, 1.0), &config());
    assert_eq!(first.shop.buy, [10, 11]);
    let mut asked = request(9.5, 700.0, 1.0);
    asked.previous = Some(first.previous);
    asked.player.owned.push(Owned { id: 12, since: 9.4 });
    let then = advise(&shelf, &judge, &asked, &config());
    assert!(then.shop.save, "{:?}", then.shop);
}
