//! What is bought and given back, or sold, leaves no place of the path empty: a sequence seen in a
//! match, each answer handed back with the next question.

use advisor::{advise, Advice, Catalog, Judge, Lane, Owned, Previous, Request, Slots};
use gamedata::gear::ItemSheet;

use crate::common::*;

const HELD: [u32; 3] = [6672, 3085, 3006];
const PATH: [u32; 4] = [3033, 6676, 3031, 3072];
/// Of the group of 3033, and one that is on no path.
const RIVAL: u32 = 3036;
const EXTRA: u32 = 3046;
/// Cheap enough for the minutes valued to tell the last place apart.
const PRICE: u32 = 2200;

fn shelf() -> Catalog {
    let mut sheets: Vec<ItemSheet> = vec![basic_boots(), boots(3006)];
    sheets.extend([6672, 3085, 6676, 3031, 3072, EXTRA].map(|id| item(id, PRICE)));
    sheets.extend([3033, RIVAL].map(|id| group(item(id, PRICE), "LastWhisper")));
    catalog(sheets)
}

fn fights() -> impl Judge {
    sum(&[
        (6672, 40.0),
        (3085, 38.0),
        (3033, 30.0),
        (6676, 28.0),
        (3031, 26.0),
        (3072, 24.0),
        (RIVAL, 10.0),
        (EXTRA, 8.0),
    ])
}

/// At the bottom, where the pair is kept apart, just back from the shop.
fn told(owned: &[u32], previous: Option<Previous>) -> Advice {
    let mut asked: Request = request(14.0, 500.0, 1.0);
    asked.player.lane = Lane::Bottom;
    asked.player.ranged = true;
    asked.player.slots = Slots {
        total: 6,
        boots_apart: true,
    };
    let held = |&id: &u32| Owned { id, since: 10.0 };
    asked.player.owned = owned.iter().map(held).collect();
    asked.last_purchase = previous.as_ref().map(|_| 14.0);
    asked.previous = previous;
    advise(&shelf(), &fights(), &asked, &config())
}

fn and(more: u32) -> Vec<u32> {
    [HELD.as_slice(), &[more]].concat()
}

fn sorted(mut ids: Vec<u32>) -> Vec<u32> {
    ids.sort_unstable();
    ids
}

#[test]
fn a_purchase_given_back_leaves_the_path_as_long_as_it_was() {
    let mut last = told(&HELD, None);
    assert_eq!(last.order, PATH);
    for bought in [RIVAL, 3072, EXTRA] {
        let after = told(&and(bought), Some(last.previous));
        assert_eq!(after.order.len(), 3, "{bought} bought: {:?}", after.order);
        last = told(&HELD, Some(after.previous));
        let back = sorted(last.order.clone());
        assert_eq!(back, sorted(PATH.to_vec()), "{bought} given back");
    }
}

#[test]
fn what_keeps_its_place_is_not_moved_by_a_purchase_given_back() {
    let first = told(&HELD, None);
    for bought in [3072, EXTRA] {
        let after = told(&and(bought), Some(first.previous.clone()));
        let back = told(&HELD, Some(after.previous));
        assert_eq!(back.order, PATH, "{bought}");
    }
}

#[test]
fn a_sale_leaves_one_more_place_to_fill_after_what_was_told() {
    let first = told(&HELD, None);
    let sold = told(&[6672, 3006], Some(first.previous));
    assert_eq!(sold.order, [3033, 6676, 3031, 3072, 3085]);
}

#[test]
fn another_bought_sold_and_the_recommended_one_bought_never_shortens_the_path() {
    let first = told(&HELD, None);
    let other = told(&and(RIVAL), Some(first.previous));
    let sold = told(&HELD, Some(other.previous));
    assert_eq!(sold.order.len(), 4, "{:?}", sold.order);
    let ours = told(&and(3033), Some(sold.previous));
    assert_eq!(ours.order, [6676, 3031, 3072]);
}
