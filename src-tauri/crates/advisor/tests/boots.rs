//! Boots are always in the path; the sum decides which pair and when.

mod common;

use advisor::{advise, appraise, Held, Owned};
use common::*;
use gamedata::gear::ItemSheet;

const PLAIN: u32 = 3001;
const ARMOURED: u32 = 3002;

fn shelf(items: u32) -> advisor::Catalog {
    let mut sheets: Vec<ItemSheet> = vec![basic_boots(), boots(PLAIN), boots(ARMOURED)];
    sheets.extend((1..=items).map(|id| item(id, 3000)));
    catalog(sheets)
}

/// Where the finished boots stand among the finished targets.
fn place(order: &[u32]) -> usize {
    let finished: Vec<u32> = order.iter().copied().filter(|&id| id != BOOTS).collect();
    finished
        .iter()
        .position(|&id| id >= 3000)
        .unwrap_or(usize::MAX)
}

#[test]
fn boots_move_when_the_judge_values_their_defence() {
    let catalog = shelf(3);
    let usual = sum(&[(1, 9.0), (2, 8.0), (3, 7.0), (PLAIN, 0.3), (ARMOURED, 0.2)]);
    let armour = sum(&[(1, 9.0), (2, 8.0), (3, 7.0), (PLAIN, 0.3), (ARMOURED, 8.0)]);
    let asked = request(3.0, 0.0, 1.0);
    let before = advise(&catalog, &usual, &asked, &config()).order;
    let after = advise(&catalog, &armour, &asked, &config()).order;
    assert!(place(&before) > place(&after), "{before:?} {after:?}");
    assert!(after.contains(&ARMOURED), "{after:?}");
    assert_eq!(place(&after), 0, "{after:?}");
}

#[test]
fn boots_never_leave_over_a_small_difference() {
    let catalog = shelf(6);
    // Every item beats a pair of boots, but not by much.
    let judge = By(|held: &Held, _, _| {
        held.items()
            .iter()
            .map(|i| if i.id < 100 { 1.0 } else { 0.05 })
            .sum::<f64>()
    });
    for minute in [2.0, 10.0, 20.0, 30.0] {
        let order = advise(&catalog, &judge, &request(minute, 0.0, 1.0), &config()).order;
        assert!(
            place(&order) < order.len(),
            "no boots at {minute}: {order:?}"
        );
    }
}

#[test]
fn boots_are_not_put_off_to_the_end_over_a_small_difference() {
    let catalog = shelf(6);
    // A pair is a little worse than nothing, even counting its speed.
    let judge = By(|held: &Held, _, _| {
        held.items()
            .iter()
            .map(|i| if i.id < 100 { 2.0 } else { -0.6 })
            .sum::<f64>()
    });
    for minute in [2.0, 10.0, 20.0] {
        let order = advise(&catalog, &judge, &request(minute, 0.0, 1.0), &config()).order;
        // Left for the end of a path, boots are never bought: that is leaving them out.
        let ahead = order
            .iter()
            .take_while(|&&id| id != BOOTS && id < 100)
            .count();
        assert!(ahead <= 2, "boots put off at {minute}: {order:?}");
    }
}

#[test]
fn boots_leave_when_they_are_clearly_a_bad_buy() {
    let catalog = shelf(6);
    // Boots that make me fight much worse, whichever pair.
    let judge = By(|held: &Held, _, _| {
        held.items()
            .iter()
            .map(|i| if i.id < 100 { 6.0 } else { -9.0 })
            .sum::<f64>()
    });
    // Rich enough that any place in the path comes soon and the boots would hurt for long.
    let asked = request(10.0, 12_000.0, 1.6);
    let order = advise(&catalog, &judge, &asked, &config()).order;
    assert!(order.iter().all(|&id| id < 100), "{order:?}");
}

#[test]
fn a_basic_pair_in_the_bag_is_a_part_of_the_pair_in_the_path() {
    let judge = |armour: f64| sum(&[(1, 9.0), (2, 8.0), (ARMOURED, armour)]);
    let catalog = shelf(2);
    let first = advise(&catalog, &judge(12.0), &request(3.0, 0.0, 1.0), &config());
    assert_eq!(place(&first.order), 0, "{:?}", first.order);
    let mut asked = request(6.0, 0.0, 1.0);
    asked.previous = Some(first.previous);
    asked.player.owned.push(Owned {
        id: BOOTS,
        since: 5.0,
    });
    // An event, and fights that would have the pair last.
    asked.situation.enemy_items = 1;
    let then = advise(&catalog, &judge(0.1), &asked, &config());
    assert_eq!(then.order[0], ARMOURED, "{:?}", then.order);
}

/// Six items of `price`, each worth `step` less than the one before, and a finished pair of `cost`
/// worth `pair` seconds.
fn pair_shelf(
    (price, step): (u32, f64),
    (cost, pair): (u32, f64),
) -> (advisor::Catalog, Vec<(u32, f64)>) {
    let mut finished = boots(PLAIN);
    (finished.price, finished.combine) = (cost, cost - 300);
    let mut sheets: Vec<ItemSheet> = vec![basic_boots(), finished];
    sheets.extend((1..=6).map(|id| item(id, price)));
    let items = (1..=6).map(|id| (id, 20.0 - step * f64::from(id)));
    let worth = items.chain([(BOOTS, 4.0), (PLAIN, pair)]).collect();
    (catalog(sheets), worth)
}

/// Fails if `order` would be worth more with its finished pair in any place from `from` on.
fn assert_soonest(
    catalog: &advisor::Catalog,
    worth: &[(u32, f64)],
    asked: &advisor::Request,
    (order, from): (&[u32], usize),
) {
    let pair = order.iter().position(|&id| id == PLAIN);
    let pair = pair.unwrap_or_else(|| panic!("no finished pair: {order:?}"));
    let sooner = (from..pair).map(|to| {
        let mut other = order.to_vec();
        let boots = other.remove(pair);
        other.insert(to, boots);
        other
    });
    let orders: Vec<Vec<u32>> = std::iter::once(order.to_vec()).chain(sooner).collect();
    let values = appraise(catalog, &sum(worth), asked, &config(), &orders);
    assert!(
        values.iter().all(|&value| value <= values[0] + 1e-9),
        "{order:?} {values:?}"
    );
}

#[test]
fn the_finished_pair_is_not_left_behind_where_sooner_is_worth_more() {
    // The basic pair takes a place, and leaves a dear finished one past the small changes.
    let (catalog, worth) = pair_shelf((2600, 1.0), (2000, 9.0));
    let asked = request(0.0, 500.0, 1.0);
    let order = advise(&catalog, &sum(&worth), &asked, &config()).order;
    let basic = order.iter().position(|&id| id == BOOTS);
    let basic = basic.unwrap_or_else(|| panic!("no path by way of the basic pair: {order:?}"));
    assert_soonest(&catalog, &worth, &asked, (&order, basic + 1));
}

#[test]
fn the_finished_pair_is_not_left_behind_with_the_basic_one_in_the_bag() {
    // Shelves where the small changes alone leave the pair last.
    let shelves = [
        (2.0, (2600, 0.3), (1100, 9.0)),
        (6.0, (2600, 2.0), (2000, 9.0)),
        (10.0, (3000, 2.0), (2000, 9.0)),
    ];
    for (minute, items, pair) in shelves {
        let (catalog, worth) = pair_shelf(items, pair);
        let mut asked = request(minute, 500.0, 1.0);
        asked.player.owned.push(Owned {
            id: BOOTS,
            since: minute - 1.0,
        });
        let order = advise(&catalog, &sum(&worth), &asked, &config()).order;
        assert_soonest(&catalog, &worth, &asked, (&order, 0));
    }
}
