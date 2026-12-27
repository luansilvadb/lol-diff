//! Items that each may be recommended, and that nobody builds together, are not in the same build.
//! The build goes on from what somebody has, and nothing already begun is refused.

mod common;

use std::collections::BTreeSet;

use advisor::{advise, Advice, Apart, Catalog, Config, Judge, Owned, Places, Request};
use common::*;
use gamedata::gear::{Category, Growth, ItemSheet};

const PART: u32 = 40;
/// An item that turns into another, and that other.
const TURNS: u32 = 5;
const TURNED: u32 = 50;

fn turning(id: u32, becomes: Option<u32>, category: Category) -> ItemSheet {
    ItemSheet {
        category,
        growth: vec![Growth {
            becomes,
            ..Growth::default()
        }],
        ..item(id, 3000)
    }
}

fn shelf() -> Catalog {
    catalog(vec![
        part(PART, 1200),
        item(1, 3000),
        made(2, 3000, &[(PART, 1200)]),
        item(3, 3000),
        item(4, 3000),
        turning(TURNS, Some(TURNED), Category::Legendary),
        turning(TURNED, None, Category::Transformed),
    ])
}

/// Left alone, they are bought in this order.
fn fights() -> impl Judge {
    sum(&[(1, 20.0), (2, 14.0), (3, 9.0), (4, 5.0), (TURNS, 1.0)])
}

fn pairs(of: &[(u32, u32)]) -> Apart {
    Apart(of.iter().copied().collect())
}

fn asked(minute: f64, apart: Apart, owned: &[u32]) -> Request {
    let mut asked = Request {
        candidates: Some(vec![1, 2, 3, 4, TURNS]),
        apart,
        ..request(minute, 0.0, 1.0)
    };
    let owned = owned.iter().map(|&id| Owned { id, since: 1.0 });
    asked.player.owned = owned.collect();
    asked
}

fn told(request: &Request) -> Advice {
    advise(&shelf(), &fights(), request, &config())
}

fn order(apart: Apart, owned: &[u32]) -> Vec<u32> {
    told(&asked(8.0, apart, owned)).order
}

#[test]
fn two_items_nobody_builds_together_are_not_in_the_same_build() {
    assert_eq!(order(Apart::default(), &[]), [1, 2, 3, 4, TURNS]);
    assert_eq!(order(pairs(&[(1, 2)]), &[]), [1, 3, 4, TURNS]);
    // Two ways to play that share nothing: the better one whole, and not the best of each.
    let ways = pairs(&[(1, 2), (1, 3), (2, 4), (3, 4)]);
    assert_eq!(order(ways, &[]), [1, 4, TURNS]);
}

#[test]
fn the_other_way_to_begin_is_a_build_of_its_own_too() {
    let apart = pairs(&[(1, 2), (3, 4)]);
    let answer = told(&asked(8.0, apart.clone(), &[]));
    let (other, _) = answer.runner_up.expect("there are two ways");
    for order in [answer.order, other] {
        assert!(order.iter().all(|&id| apart.goes(id, &order)), "{order:?}");
    }
}

#[test]
fn the_build_goes_on_from_the_item_somebody_has_finished() {
    let apart = || pairs(&[(1, 4), (2, 4), (2, 3)]);
    assert_eq!(order(apart(), &[]), [1, 2, TURNS]);
    assert_eq!(order(apart(), &[4]), [3, TURNS]);
    // What an item turned into goes by the item it was.
    let turned = || pairs(&[(1, TURNS), (2, TURNS)]);
    for held in [TURNS, TURNED] {
        assert_eq!(order(turned(), &[held])[..2], [3, 4]);
    }
}

#[test]
fn where_nothing_goes_with_what_is_held_anything_goes() {
    let alone = pairs(&[(1, 4), (2, 4), (3, 4), (4, TURNS)]);
    assert_eq!(order(alone, &[4]), [1, 2, 3, TURNS]);
}

#[test]
fn an_item_with_a_part_in_the_bag_is_not_refused() {
    let request = |begun: &[u32]| Request {
        places: Places {
            begun: begun.to_vec(),
            ..Places::default()
        },
        ..asked(8.0, pairs(&[(1, 2), (2, 3)]), &[3])
    };
    assert_eq!(told(&request(&[])).order, [1, 4, TURNS]);
    // It may be the next one, and what comes after it goes with it.
    let costly = sum(&[(1, 9.0), (2, 30.0), (4, 5.0), (TURNS, 1.0)]);
    let answer = advise(&shelf(), &costly, &request(&[2]), &config());
    assert_eq!(answer.order, [2, 4, TURNS]);
}

/// What was recommended before somebody finished another item, or before there was a rule.
#[test]
fn the_item_somebody_is_after_is_never_refused_and_the_rest_goes_with_it() {
    let mut first = asked(8.0, Apart::default(), &[]);
    first.candidates = Some(vec![1, 2, 3, TURNS]);
    let before = told(&first).previous;
    assert_eq!(before.order, [1, 2, 3, TURNS]);
    let apart = || pairs(&[(1, 3), (1, 4)]);
    let mut nothing = asked(9.0, apart(), &[]);
    nothing.previous = Some(before.clone());
    let mut tower = nothing.clone();
    tower.situation.towers_down = 1;
    // Right after buying, off the path, what it is never built with.
    let mut bought = asked(9.0, apart(), &[4]);
    bought.last_purchase = Some(9.0);
    bought.previous = Some(before.clone());
    for request in [nothing, tower, bought.clone()] {
        let order = told(&request).order;
        assert_eq!(order[0], 1);
        assert!(!order.contains(&3), "{order:?}");
    }
    // A little later the build follows what was finished.
    bought.last_purchase = None;
    assert_eq!(told(&bought).order, [2, 3, TURNS]);
}

#[test]
fn a_build_is_finished_with_what_goes_with_it_however_little_it_looks_like() {
    let ids: Vec<u32> = (1..=20).collect();
    let shelf = catalog(ids.iter().map(|&id| item(id, 3000)).collect());
    let worth: Vec<(u32, f64)> = ids.iter().map(|&id| (id, 30.0 - f64::from(id))).collect();
    // The best one goes with none of the next dozen.
    let split: BTreeSet<(u32, u32)> = (2..=14).map(|other| (1, other)).collect();
    let asked = Request {
        candidates: Some(ids),
        apart: Apart(split),
        // Whatever is bought, it begins with the best one.
        places: Places {
            of: vec![vec![1]],
            ..Places::default()
        },
        ..request(8.0, 0.0, 1.0)
    };
    let few = Config {
        candidates: 6,
        ..config()
    };
    let answer = advise(&shelf, &sum(&worth), &asked, &few);
    assert_eq!(answer.order, [1, 15, 16, 17, 18]);
}

/// Whoever cut the candidates down has to know when nothing is left of a way to play.
#[test]
fn a_choice_that_too_few_items_go_with_is_told_to_be_let_go() {
    const CHOSEN: u32 = 1_000;
    let ids: Vec<u32> = (1..=12).collect();
    let shelf = catalog(ids.iter().map(|&id| item(id, 3000)).collect());
    let given_up = |offered: u32| {
        let asked = Request {
            candidates: Some((1..=offered).collect()),
            going: vec![CHOSEN],
            ..asked(8.0, pairs(&[(1, CHOSEN), (2, CHOSEN), (3, CHOSEN)]), &[])
        };
        asked.lets_go(&shelf)
    };
    assert_eq!((given_up(6), given_up(12)), (1, 0));
}
