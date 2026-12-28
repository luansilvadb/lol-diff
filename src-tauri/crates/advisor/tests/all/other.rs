//! What is searched for beside the path that was told: the rest of it where something no longer
//! goes, and another path to tell with it.

use advisor::{advise, Advice, Apart, Catalog, Held, Owned, Places};

use crate::common::*;
use crate::late::{later, PRICE};

#[test]
fn a_purchase_that_opens_a_hole_further_on_holds_the_next_item_by_the_margin() {
    const STRAY: u32 = 6;
    let shelf = catalog((1..=8).map(|id| item(id, PRICE)).collect());
    let judge = |seventh: f64| sum(&[(1, 30.0), (2, 28.0), (3, 12.0), (4, 10.0), (7, seventh)]);
    let apart = Apart([(4, STRAY)].into_iter().collect());
    let mut asked = request(0.0, 500.0, 1.0);
    asked.apart = apart.clone();
    let before = advise(&shelf, &judge(1.0), &asked, &config());
    assert_eq!(before.order[..4], [1, 2, 3, 4]);
    let mut asked = later(&before);
    asked.apart = apart;
    asked.player.owned = vec![Owned {
        id: STRAY,
        since: 5.0,
    }];
    // Item 7 is a hair ahead of the next one, which is not enough to change one's mind.
    let after = advise(&shelf, &judge(30.3), &asked, &config());
    assert_eq!(after.order[0], 1, "{:?}", after.order);
    assert!(!after.order.contains(&4), "{:?}", after.order);
    assert_eq!(after.order.len(), 4, "{:?}", after.order);
    // Far ahead, it is the next one.
    let after = advise(&shelf, &judge(60.0), &asked, &config());
    assert_eq!(after.order[0], 7, "{:?}", after.order);
}

/// Items 1 to 5, the first two ready in the minutes valued: of 5000 to 7000 gold, in that order.
fn dearer() -> Catalog {
    catalog((1..=5).map(|id| item(id, 4500 + 500 * id)).collect())
}

#[test]
fn a_path_that_differs_only_where_it_is_filled_again_is_never_the_second() {
    let judge = sum(&[(1, 30.0), (2, 28.0), (3, 8.0), (4, 7.9), (5, 7.8)]);
    let before = advise(&dearer(), &judge, &request(0.0, 500.0, 1.0), &config());
    assert_eq!(before.order, [1, 2, 3, 4, 5]);
    let told = |advice: &Advice| {
        let same = |(order, _): &(Vec<u32>, f64)| order[..2] == advice.order[..2];
        assert!(!advice.runner_up.iter().any(same), "{:?}", advice.runner_up);
    };
    told(&before);
    let mut asked = later(&before);
    asked.situation.enemy_items = 1;
    let after = advise(&dearer(), &judge, &asked, &config());
    assert!(after.kept);
    told(&after);
}

#[test]
fn a_second_path_has_its_last_places_filled_by_the_fights() {
    // Item 8 pays only past the minutes valued, and both paths end with it.
    let shelf = catalog((1..=8).map(|id| item(id, PRICE)).collect());
    let judge = By(|held: &Held, _, minute: f64| {
        let own = [30.0, 29.5, 10.0, 9.0, 8.0, 7.0, 6.0, 0.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let late = minute > 31.0 && held.has(8);
        sum + if late { 20.0 } else { 0.0 }
    });
    let told = |previous| {
        let mut asked = request(0.0, 500.0, 1.0);
        // Only item 3 is bought third: the other path has to differ before that.
        asked.places = Places {
            of: vec![vec![], vec![], vec![3]],
            ..Places::default()
        };
        asked.previous = previous;
        asked.situation.enemy_items = u32::from(asked.previous.is_some());
        advise(&shelf, &judge, &asked, &config())
    };
    let before = told(None);
    for advice in [told(Some(before.previous.clone())), before] {
        let (other, _) = advice.runner_up.expect("a second path");
        assert_ne!(
            other[..2],
            advice.order[..2],
            "{other:?} {:?}",
            advice.order
        );
        assert!(other.contains(&8), "{other:?} {:?}", advice.order);
    }
}

/// The paths before and after a purchase that item 4 and one of the two pairs no longer go with,
/// each pair worth `worn`.
fn swapped(price: u32, worn: f64) -> (Vec<u32>, Vec<u32>) {
    const STRAY: u32 = 6;
    let mut sheets = vec![boots(3001), boots(3002)];
    sheets.extend((1..=8).map(|id| item(id, price)));
    let shelf = catalog(sheets);
    let judge = |seventh: f64| {
        let items = [(1, 30.0), (2, 28.0), (3, 12.0), (4, 10.0), (7, seventh)];
        sum(&[items.as_slice(), &[(3001, worn), (3002, worn)]].concat())
    };
    let before = advise(&shelf, &judge(1.0), &request(0.0, 500.0, 1.0), &config());
    let mut asked = later(&before);
    asked.apart = Apart([(4, STRAY), (STRAY, 3001)].into_iter().collect());
    asked.player.owned = vec![Owned {
        id: STRAY,
        since: 5.0,
    }];
    // Item 7 is a hair ahead of the next one, which is not enough to change one's mind.
    let after = advise(&shelf, &judge(30.3), &asked, &config());
    (before.order, after.order)
}

#[test]
fn boots_swapped_at_the_start_of_a_path_open_no_hole() {
    let (before, after) = swapped(PRICE, 40.0);
    assert_eq!(before, [3001, 1, 2, 3, 4, 7]);
    assert_eq!(after, [3002, 1, 2, 7, 3]);
}

#[test]
fn what_still_goes_after_swapped_boots_stays_in_its_place() {
    // Cheap enough for the fourth place to count in the minutes valued.
    let (before, after) = swapped(2600, 6.0);
    assert_eq!(before, [1, 2, 3001, 3, 4, 7]);
    assert_eq!(after, [1, 2, 3002, 3, 7]);
}

#[test]
fn a_path_that_lost_an_item_is_not_told_as_kept() {
    const STRAY: u32 = 6;
    let shelf = catalog((1..=8).map(|id| item(id, PRICE)).collect());
    // Item 8 pays only past the minutes valued: only the filling of the last places takes it, and
    // what is told as kept is not filled again.
    let judge = By(|held: &Held, _, minute: f64| {
        let own = [30.0, 28.0, 12.0, 10.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let late = minute > 31.0 && held.has(8);
        sum + if late { 9.0 } else { 0.0 }
    });
    let apart = Apart([(4, STRAY)].into_iter().collect());
    let mut asked = request(0.0, 500.0, 1.0);
    asked.apart = apart.clone();
    let before = advise(&shelf, &judge, &asked, &config());
    assert_eq!(before.order, [1, 2, 3, 4, 8]);
    // Just bought, when nothing is searched; and later, when a search finds nothing better.
    for last_purchase in [Some(6.0), None] {
        let mut asked = later(&before);
        asked.apart = apart.clone();
        asked.last_purchase = last_purchase;
        asked.player.owned = vec![Owned {
            id: STRAY,
            since: 6.0,
        }];
        let after = advise(&shelf, &judge, &asked, &config());
        assert_eq!(after.order, [1, 2, 3, 8], "{last_purchase:?}");
        assert!(!after.kept, "{last_purchase:?}");
    }
}

#[test]
fn boots_swapped_alone_are_told_as_a_change_and_nothing_else_moves() {
    const STRAY: u32 = 6;
    let mut sheets = vec![boots(3001), boots(3002)];
    sheets.extend((1..=8).map(|id| item(id, PRICE)));
    let shelf = catalog(sheets);
    let judge = sum(&[(1, 30.0), (2, 28.0), (3, 12.0), (3001, 40.0), (3002, 40.0)]);
    let before = advise(&shelf, &judge, &request(0.0, 500.0, 1.0), &config());
    assert!(before.order.contains(&3001), "{:?}", before.order);
    let mut asked = later(&before);
    asked.apart = Apart([(STRAY, 3001)].into_iter().collect());
    asked.player.owned = vec![Owned {
        id: STRAY,
        since: 6.0,
    }];
    let after = advise(&shelf, &judge, &asked, &config());
    assert!(!after.kept, "{:?}", after.order);
    assert_eq!(after.swapped, Some((3001, 3002)));
    // The bag holds one more item, and the last place of the path goes for it.
    let pair = |&id: &u32| if id == 3001 { 3002 } else { id };
    let expected: Vec<u32> = before.order.iter().map(pair).collect();
    assert!(
        expected.starts_with(&after.order),
        "{:?} {expected:?}",
        after.order
    );
}

#[test]
fn all_that_is_as_good_is_told_beside_the_path() {
    let shelf = catalog((1..=4).map(|id| item(id, PRICE)).collect());
    let judge = sum(&[(1, 30.0), (2, 10.0), (3, 10.0), (4, 10.0)]);
    let mut asked = request(0.0, 500.0, 1.0);
    // Only one of the three equals has a place beside item 1.
    asked.apart = Apart([(2, 3), (2, 4), (3, 4)].into_iter().collect());
    let advice = advise(&shelf, &judge, &asked, &config());
    let second = advice.runner_up.iter().flat_map(|(order, _)| order);
    let told: Vec<u32> = advice
        .order
        .iter()
        .chain(second)
        .chain(advice.also.iter().flatten())
        .copied()
        .collect();
    for id in [2, 3, 4] {
        assert!(told.contains(&id), "{id}: {:?} {told:?}", advice.order);
    }
}
