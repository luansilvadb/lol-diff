//! What is as good as the path told, and is told with it.

use advisor::{advise, Advice, Apart, Held};

use crate::common::*;
use crate::late::PRICE;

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
