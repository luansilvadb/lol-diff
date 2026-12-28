//! What is as good as the path told: which of them is told, and what is told with it.

use std::collections::BTreeMap;

use advisor::{advise, Advice, Apart, Handicap, Held, Request};

use crate::common::*;
use crate::late::PRICE;

/// Items 2 and 3 do not go together. Item 2 is the cheaper one and the rarer one, `cost` being
/// what it has to prove as the second item, and the fights have it ahead by just that: a tie.
fn tie(cost: f64) -> Vec<u32> {
    tie_at(PRICE, cost, cost)
}

/// The same with items of `price`, item 2 being `lead` seconds ahead of item 3.
fn tie_at(price: u32, lead: f64, cost: f64) -> Vec<u32> {
    let cheaper = vec![item(1, price), item(2, price - 1), item(3, price)];
    let judge = sum(&[(1, 40.0), (2, 20.0 + lead), (3, 20.0)]);
    let mut handicap = Handicap::default();
    if cost > 0.0 {
        handicap.places[1] = BTreeMap::from([(2, cost)]);
    }
    let asked = Request {
        apart: Apart([(2, 3)].into_iter().collect()),
        handicap,
        ..request(8.0, 0.0, 1.0)
    };
    advise(&catalog(cheaper), &judge, &asked, &config()).order
}

#[test]
fn of_two_as_good_the_most_used_is_told_and_not_the_cheapest() {
    assert_eq!(tie(0.25), [1, 3]);
}

#[test]
fn of_two_used_about_alike_or_not_counted_the_cheapest_is_told() {
    assert_eq!(tie(0.01), [1, 2]);
    assert_eq!(tie(0.0), [1, 2]);
}

#[test]
fn a_tie_the_discount_makes_gives_up_no_more_of_the_fights_than_a_tie_does() {
    // Items this cheap are both held within the minutes valued, and there the 4.8 s item 2 is ahead
    // by and the 3 s it has to prove come to the same: a tie. By the fights alone item 3 is some
    // parts in a hundred behind.
    assert_eq!(tie_at(2000, 4.8, 3.0), [1, 2]);
}

#[test]
fn a_tie_never_puts_the_boots_off() {
    // Item 3 is the common one of the two, and dearer: the boots behind it would be ready later,
    // though they stand in the same place.
    let shelf = catalog(vec![
        basic_boots(),
        boots(BOOTS + 1),
        item(1, 3000),
        item(2, 2000),
        item(3, 3400),
    ]);
    let judge = sum(&[(1, 1000.0), (2, 10.0), (3, 10.0)]);
    let mut asked = Request {
        apart: Apart([(2, 3)].into_iter().collect()),
        ..request(8.0, 0.0, 1.0)
    };
    asked.handicap.places[1] = BTreeMap::from([(2, 0.25)]);
    let order = advise(&shelf, &judge, &asked, &config()).order;
    assert!(order.contains(&2) && !order.contains(&3), "{order:?}");
}

#[test]
fn a_tie_never_gives_up_what_answers_the_enemies() {
    // Item 4 adds much beside items 1 and 2, and takes the last place of their path, filled once
    // the path is chosen. Beside items 1 and 3, the common ones, nothing asks for it.
    let price = |id: u32| PRICE - u32::from(id == 2);
    let shelf = catalog((1..=5).map(|id| item(id, price(id))).collect());
    let judge = By(|held: &Held, _, _| {
        let own = [30.0, 20.25, 20.0, 1.0, 5.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let company = [1, 2, 4].into_iter().all(|id| held.has(id));
        sum + if company { 50.0 } else { 0.0 }
    });
    let mut asked = request(0.0, 500.0, 1.0);
    // Three items are planned, and 2 and 3 do not go together.
    asked.player.slots.total = 4;
    asked.apart = Apart([(2, 3)].into_iter().collect());
    asked.handicap.places[1] = BTreeMap::from([(2, 0.25)]);
    let order = |asked: &Request| advise(&shelf, &judge, asked, &config()).order;
    assert_eq!(order(&asked), [1, 3, 5]);
    asked.handicap.answers.insert(4);
    assert_eq!(order(&asked), [1, 2, 4]);
}

#[test]
fn the_next_item_of_a_match_is_not_swapped_over_a_tie() {
    let cheaper = vec![item(2, PRICE - 1), item(3, PRICE)];
    let shelf = catalog(cheaper);
    let asked = Request {
        apart: Apart([(2, 3)].into_iter().collect()),
        ..request(8.0, 0.0, 1.0)
    };
    let judge = sum(&[(2, 20.0), (3, 20.0)]);
    let before = advise(&shelf, &judge, &asked, &config());
    assert_eq!(before.order, [2]);
    let mut now = Request {
        previous: Some(before.previous),
        ..asked
    };
    now.player = request(9.0, 0.0, 1.0).player;
    now.situation.enemy_items = 3;
    now.handicap.places[0] = BTreeMap::from([(2, 0.25)]);
    let judge = sum(&[(2, 20.25), (3, 20.0)]);
    assert_eq!(advise(&shelf, &judge, &now, &config()).order, [2]);
}

/// Everything the answer shows: the path, the second one and what else is as good.
fn told(advice: &Advice) -> Vec<u32> {
    let second = advice.runner_up.iter().flat_map(|(order, _)| order);
    let also = advice.also.iter().flatten();
    let all = advice.order.iter().chain(second).chain(also);
    all.copied().collect()
}

#[test]
fn all_that_is_as_good_is_told_beside_the_path() {
    let shelf = catalog((1..=4).map(|id| item(id, PRICE)).collect());
    let judge = sum(&[(1, 30.0), (2, 10.0), (3, 10.0), (4, 10.0)]);
    let mut asked = request(0.0, 500.0, 1.0);
    // Only one of the three equals has a place beside item 1.
    asked.apart = Apart([(2, 3), (2, 4), (3, 4)].into_iter().collect());
    let advice = advise(&shelf, &judge, &asked, &config());
    let told = told(&advice);
    for id in [2, 3, 4] {
        assert!(told.contains(&id), "{id}: {:?} {told:?}", advice.order);
    }
}

#[test]
fn what_stood_in_a_place_filled_again_is_not_taken_for_told() {
    // Item 5 pays only past the minutes valued: it takes the third place of both paths.
    let shelf = catalog((1..=5).map(|id| item(id, PRICE)).collect());
    let judge = By(|held: &Held, _, minute: f64| {
        let own = [30.0, 10.0, 10.0, 10.0, 0.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let late = minute > 31.0 && held.has(5);
        sum + if late { 50.0 } else { 0.0 }
    });
    let mut asked = request(0.0, 500.0, 1.0);
    // Three items are planned, and 2 and 3 do not go together.
    asked.player.slots.total = 4;
    asked.apart = Apart([(2, 3)].into_iter().collect());
    let advice = advise(&shelf, &judge, &asked, &config());
    let told = told(&advice);
    for id in [2, 3, 4] {
        assert!(told.contains(&id), "{id}: {:?} {told:?}", advice.order);
    }
}
