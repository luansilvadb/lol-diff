//! The first finished items of a build are those that may be the first ones, for whoever says which
//! may. The fights choose among them, and all that comes later is theirs alone.

mod common;

use advisor::{advise, Advice, Catalog, Config, Judge, Owned, Places, Request};
use common::*;
use gamedata::gear::{Category, Growth, ItemSheet};

const PART: u32 = 40;
/// What a support begins with, and what it turns into.
const QUEST: u32 = 60;
const DONE: u32 = 61;
/// Listed for a place and in no shop.
const GONE: u32 = 99;

fn quest(id: u32, becomes: Option<u32>, category: Category) -> ItemSheet {
    ItemSheet {
        category,
        growth: vec![Growth {
            becomes,
            ..Growth::default()
        }],
        ..item(id, 400)
    }
}

fn shelf() -> Catalog {
    catalog(vec![
        part(PART, 1200),
        made(1, 3000, &[(PART, 1200)]),
        item(2, 3000),
        item(3, 3000),
        item(4, 3000),
        quest(QUEST, Some(DONE), Category::Support),
        quest(DONE, None, Category::Transformed),
    ])
}

/// Left alone, they are bought in this order.
fn fights() -> impl Judge {
    sum(&[(1, 20.0), (2, 14.0), (3, 9.0), (4, 5.0)])
}

fn listed(of: &[&[u32]]) -> Places {
    Places {
        of: of.iter().map(|ids| ids.to_vec()).collect(),
        ..Places::default()
    }
}

fn asked(minute: f64, places: Places, owned: &[u32]) -> Request {
    let mut asked = Request {
        candidates: Some(vec![1, 2, 3, 4]),
        places,
        ..request(minute, 0.0, 1.0)
    };
    let owned = owned.iter().map(|&id| Owned { id, since: 1.0 });
    asked.player.owned = owned.collect();
    asked
}

fn told(request: &Request) -> Advice {
    advise(&shelf(), &fights(), request, &config())
}

fn order(places: Places, owned: &[u32]) -> Vec<u32> {
    told(&asked(8.0, places, owned)).order
}

#[test]
fn the_first_item_is_one_that_may_be_the_first_and_so_is_the_second() {
    assert_eq!(order(Places::default(), &[]), [1, 2, 3, 4]);
    assert_eq!(order(listed(&[&[3, 4]]), &[]), [3, 1, 2, 4]);
    assert_eq!(order(listed(&[&[3], &[4]]), &[]), [3, 4, 1, 2]);
}

#[test]
fn with_one_item_finished_only_the_second_is_asked_about() {
    let places = || listed(&[&[2], &[4]]);
    assert_eq!(order(places(), &[3]), [4, 1, 2]);
    // The item of a quest is not one of them, whatever it goes by.
    for quest in [QUEST, DONE] {
        assert_eq!(order(places(), &[quest])[..2], [2, 4]);
    }
}

#[test]
fn with_two_items_finished_anything_goes() {
    assert_eq!(order(listed(&[&[4], &[4]]), &[2, 3]), [1, 4]);
}

#[test]
fn a_place_that_nothing_listed_can_take_is_free() {
    assert_eq!(order(listed(&[&[GONE], &[1]]), &[]), [1, 2, 3, 4]);
}

#[test]
fn what_may_go_anywhere_is_never_refused() {
    let places = Places {
        anywhere: vec![1],
        ..listed(&[&[3], &[4]])
    };
    assert_eq!(order(places, &[]), [1, 4, 2, 3]);
}

#[test]
fn an_item_with_a_part_in_the_bag_may_be_the_next_one_and_no_other() {
    let begun = |id: u32| Places {
        begun: vec![id],
        ..listed(&[&[3], &[4]])
    };
    assert_eq!(order(begun(1), &[]), [1, 4, 2, 3]);
    assert_eq!(order(begun(1), &[3]), [1, 2, 4]);
    // Worth less than the one that may be the first, it still waits for the third place.
    assert_eq!(order(begun(4), &[3]), [4, 1, 2]);
    let last = Places {
        begun: vec![2],
        ..listed(&[&[1], &[4]])
    };
    assert_eq!(order(last, &[]), [1, 4, 2, 3]);
}

#[test]
fn the_other_way_to_begin_keeps_to_the_places_too() {
    let places = listed(&[&[3, 4], &[2, 4]]);
    let answer = told(&asked(8.0, places.clone(), &[]));
    let (other, _) = answer.runner_up.expect("there are two ways");
    for order in [answer.order, other] {
        let right = |place: usize| places.lists(place, order[place]);
        assert!(right(0) && right(1), "{order:?}");
    }
}

/// What the rule says now may not be what it said when the item was recommended.
#[test]
fn the_item_somebody_is_after_is_never_refused() {
    let before = told(&asked(8.0, Places::default(), &[])).previous;
    let places = || listed(&[&[3], &[4]]);
    let mut nothing = asked(9.0, places(), &[]);
    let mut tower = nothing.clone();
    tower.situation.towers_down = 1;
    // With a part of it bought, not even what may change everything does.
    let mut begun = asked(9.0, places(), &[PART]);
    begun.situation.enemy_items = 3;
    for request in [&mut nothing, &mut tower, &mut begun] {
        request.previous = Some(before.clone());
        assert_eq!(told(request).order[0], 1);
    }
}

#[test]
fn whatever_may_be_the_first_is_weighed_however_many_look_better() {
    let ids: Vec<u32> = (1..=20).collect();
    let shelf = catalog(ids.iter().map(|&id| item(id, 3000)).collect());
    let worth: Vec<(u32, f64)> = ids.iter().map(|&id| (id, 30.0 - f64::from(id))).collect();
    let asked = Request {
        candidates: Some(ids),
        places: listed(&[&[19, 20], &[18]]),
        ..request(8.0, 0.0, 1.0)
    };
    let few = Config {
        candidates: 6,
        ..config()
    };
    let answer = advise(&shelf, &sum(&worth), &asked, &few);
    assert_eq!(answer.order[..3], [19, 18, 1]);
}
