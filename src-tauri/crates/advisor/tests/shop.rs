//! What to buy now: the part of the path that helps most, never one off it, or nothing yet.

mod common;

use advisor::{advise, explain, Catalog, Owned};
use common::*;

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
