//! The places of a path that the minutes valued do not reach: filled by the same fights, with what
//! completes the bag there is by then.

use advisor::{advise, Advice, Catalog, Held, Judge, Previous};

use crate::common::*;

/// Of this price two items fit in the minutes valued before a match, and no third.
const PRICE: u32 = 5200;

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
