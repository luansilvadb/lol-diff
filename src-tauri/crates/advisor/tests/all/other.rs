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
