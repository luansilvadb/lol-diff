//! The places of a path that the minutes valued do not reach: filled by the same fights, with what
//! completes the bag there is by then.

use advisor::{advise, Advice, Apart, Catalog, Held, Judge, Owned, Places, Previous, Request};

use crate::common::*;

/// Of this price two items fit in the minutes valued before a match, and no third.
pub(crate) const PRICE: u32 = 5200;

fn shelf() -> Catalog {
    catalog((1..=8).map(|id| item(id, PRICE)).collect())
}

/// Every item gives its own seconds, and with `company` the worst of them adds much to the two
/// best.
fn fights(company: bool) -> impl Judge {
    By(move |held: &Held, _, _| {
        let own = [0.0, 30.0, 28.0, 10.0, 10.0, 10.0, 10.0, 12.0, 1.0];
        let held_ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = held_ids.filter_map(|id| own.get(id)).sum();
        let all = company && [1, 2, 8].into_iter().all(|id| held.has(id));
        sum + if all { 50.0 } else { 0.0 }
    })
}

fn told(company: bool, previous: Option<Previous>) -> Advice {
    let mut asked = request(0.0, 500.0, 1.0);
    asked.previous = previous;
    advise(&shelf(), &fights(company), &asked, &config())
}

#[test]
fn the_last_places_take_what_completes_the_bag_that_is_there() {
    assert_eq!(told(false, None).order[..3], [1, 2, 7]);
    assert_eq!(told(true, None).order[..3], [1, 2, 8]);
}

#[test]
fn a_place_filled_again_holds_a_rare_item_to_what_it_has_to_prove() {
    // Item 7 is 2 s ahead of the others that could take the third place.
    let against = |cost: f64| {
        let mut asked = request(0.0, 500.0, 1.0);
        asked.handicap.places[2].insert(7, cost);
        advise(&shelf(), &fights(false), &asked, &config()).order[..3].to_vec()
    };
    assert_eq!(against(0.1), [1, 2, 7], "a clear lead beats how rare it is");
    assert_eq!(against(5.0), [1, 2, 3]);
}

#[test]
fn what_fits_in_the_minutes_valued_does_not_change_for_the_last_places() {
    let (alone, together) = (told(false, None), told(true, None));
    assert_eq!(alone.ready.len(), 2, "{:?}", alone.ready);
    assert_eq!(alone.ready, together.ready);
    assert_eq!(alone.order[..2], together.order[..2]);
    assert_ne!(alone.order[2..], together.order[2..]);
    // Five: the sixth place is the one of the boots, which nobody sells here.
    assert_eq!(together.order.len(), 5);
}

#[test]
fn a_recommendation_that_stays_keeps_its_last_places() {
    let before = told(false, None);
    let after = told(true, Some(before.previous.clone()));
    assert!(after.kept);
    assert_eq!(after.order, before.order);
}

/// Asked again a while later, so that all but the next item is open.
pub(crate) fn later(before: &Advice) -> Request {
    let mut asked = request(6.0, 500.0, 1.0);
    asked.previous = Some(before.previous.clone());
    asked
}

#[test]
fn a_locked_item_that_lost_its_place_takes_nothing_from_the_build() {
    let before = told(false, None);
    assert_eq!(before.order[0], 1);
    let mut asked = later(&before);
    // Item 1 stays as the next one, and is no longer one of those a build begins with.
    asked.places = Places {
        of: vec![vec![3, 4]],
        ..Places::default()
    };
    let turned = sum(&[(1, 30.0), (2, 5.0), (3, 29.0), (4, 9.0)]);
    let after = advise(&shelf(), &turned, &asked, &config());
    assert!(!after.kept);
    assert_eq!(after.order[0], 1);
    assert_eq!(after.order.len(), before.order.len(), "{:?}", after.order);
}

#[test]
fn a_locked_item_that_no_longer_goes_with_a_purchase_takes_nothing_from_the_build() {
    const HALF: u32 = 10;
    const STRAY: u32 = 6;
    let mut sheets = vec![part(HALF, 1500), made(1, PRICE, &[(HALF, 1500)])];
    sheets.extend((2..=8).map(|id| item(id, PRICE)));
    let shelf = catalog(sheets);
    // Item 8 pays only past the minutes valued: only the filling puts it in its place.
    let judge = |second: f64, third: f64| {
        By(move |held: &Held, _, minute: f64| {
            let own = [30.0, second, third, 0.0, 0.0, 0.0, 0.0, 0.0];
            let ids = held.items().iter().map(|one| one.id as usize);
            let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
            let late = minute > 31.0 && held.has(8);
            sum + if late { 9.0 } else { 0.0 }
        })
    };
    let apart = Apart([(1, STRAY)].into_iter().collect());
    let mut asked = request(0.0, 500.0, 1.0);
    asked.apart = apart.clone();
    let before = advise(&shelf, &judge(28.0, 12.0), &asked, &config());
    assert_eq!(before.order[0], 1);
    let mut asked = later(&before);
    asked.apart = apart;
    asked.player.owned = [HALF, STRAY].map(|id| Owned { id, since: 5.0 }).to_vec();
    // The second place changes hands, so the path is told anew.
    let after = advise(&shelf, &judge(5.0, 29.0), &asked, &config());
    assert!(!after.kept);
    assert_eq!(after.order[..2], [1, 3]);
    // What was bought off the path takes one place of the five.
    assert_eq!(after.order.len(), 4, "{:?}", after.order);
    assert_eq!(after.order[2], 8, "{:?}", after.order);
}

/// Cheap enough for four items to fit in the minutes valued, and no fifth.
const CHEAPER: u32 = 2600;

#[test]
fn what_differs_only_in_the_places_filled_again_is_no_second_path() {
    // Item 5 has a part that is bought within the minutes valued, so a search that goes on to it
    // is a hair ahead. Item 8 pays only past them all, where the filling alone looks.
    const PART: u32 = 105;
    let mut sheets = vec![part(PART, 300), made(5, CHEAPER, &[(PART, 300)])];
    sheets.extend([1, 2, 3, 4, 6, 7, 8].map(|id| item(id, CHEAPER)));
    let shelf = catalog(sheets);
    let judge = By(|held: &Held, _, minute: f64| {
        let own = [30.0, 28.0, 20.0, 19.0, 3.0, 3.0, 3.0, 3.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let part = if held.has(PART) { 12.0 } else { 0.0 };
        let late = minute > 31.0 && held.has(8);
        sum + part + if late { 9.0 } else { 0.0 }
    });
    let before = advise(&shelf, &judge, &request(0.0, 500.0, 1.0), &config());
    assert_eq!(before.ready.len(), 4, "{:?}", before.ready);
    // More gold than is usual: the paths found with the usual gold are valued again with mine,
    // and only a few of those that tie go along.
    let mut asked = request(0.5, 500.0, 1.2);
    asked.previous = Some(before.previous.clone());
    // Enough for everything to be weighed again, and nothing to change.
    asked.situation.enemy_items = 1;
    let after = advise(&shelf, &judge, &asked, &config());
    assert!(after.kept);
    assert_eq!(after.order, before.order);
    let (other, _) = after.runner_up.expect("a second path");
    assert_ne!(other[..4], after.order[..4], "{other:?} {:?}", after.order);
}

/// Item 5 pays only past the minutes valued in the company of 1 and 2, and item 6 in that of 5 too.
/// Item 6 does not go with 3 nor with 4.
#[test]
fn what_an_earlier_place_took_leaves_no_later_place_empty() {
    let shelf = catalog((1..=6).map(|id| item(id, PRICE)).collect());
    let judge = By(|held: &Held, _, minute: f64| {
        let own = [30.0, 28.0, 10.0, 9.0, 1.0, 1.0];
        let ids = held.items().iter().map(|one| one.id as usize);
        let sum: f64 = ids.filter_map(|id| own.get(id - 1)).sum();
        let company = minute > 31.0 && [1, 2, 5].into_iter().all(|id| held.has(id));
        let more = if held.has(6) { 50.0 } else { 0.0 };
        sum + if company { 50.0 + more } else { 0.0 }
    });
    let mut asked = request(0.0, 500.0, 1.0);
    asked.apart = Apart([(3, 6), (4, 6)].into_iter().collect());
    let told = advise(&shelf, &judge, &asked, &config());
    // Filled place by place, 5 and then 6 are taken and nothing is left for the last one.
    assert_eq!(told.order, [1, 2, 3, 4, 5]);
}
