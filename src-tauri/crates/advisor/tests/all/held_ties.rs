//! Ties in a match, with something already recommended: what was told is held against the path
//! that starts cheapest and against the most used one.

use std::collections::BTreeMap;

use advisor::{advise, Advice, Apart, Owned, Request, Scene};

use crate::common::*;
use crate::late::later;

/// Cheap enough for every place of these paths to be reached in the minutes valued.
const PRICE: u32 = 2600;

#[test]
fn a_path_searched_again_past_a_hole_takes_the_most_used_of_two_as_good() {
    // Item 2 is the cheaper one and the rarer one, ahead by just what it has to prove. Item 4 is
    // what the purchase of item 6 takes off the path.
    const STRAY: u32 = 6;
    let price = |id: u32| PRICE - u32::from(id == 2);
    let shelf = catalog([1, 2, 3, 4, STRAY].map(|id| item(id, price(id))).to_vec());
    let judge = sum(&[(1, 40.0), (2, 20.25), (3, 20.0), (4, 30.0)]);
    let asked = |mut asked: Request| {
        asked.apart = Apart([(2, 3), (4, STRAY)].into_iter().collect());
        for place in [1, 2] {
            asked.handicap.places[place] = BTreeMap::from([(2, 0.25)]);
        }
        asked.player.slots.total = 4;
        asked
    };
    let before = advise(&shelf, &judge, &asked(request(0.0, 500.0, 1.0)), &config());
    assert_eq!(before.order, [1, 4, 3]);
    let mut now = asked(later(&before));
    now.player.owned = vec![Owned {
        id: STRAY,
        since: 5.0,
    }];
    assert_eq!(advise(&shelf, &judge, &now, &config()).order, [1, 3]);
}

#[test]
fn a_tie_between_boots_never_swaps_the_recommended_pair_when_the_rest_changes() {
    // The two pairs cost the same, and the rare one comes first by its id. Item 5 turns strong.
    const RARE: u32 = BOOTS + 1;
    const USED: u32 = BOOTS + 2;
    let shelf = catalog(vec![
        basic_boots(),
        boots(RARE),
        boots(USED),
        item(1, PRICE),
        item(4, PRICE),
        item(5, PRICE),
    ]);
    let asked = |mut asked: Request| {
        asked.handicap.boots = BTreeMap::from([(RARE, 0.25)]);
        asked.player.slots.total = 3;
        asked
    };
    let judge = |fifth: f64| {
        By(move |held: &advisor::Held, _: Scene, _: f64| {
            let own = |id: u32| match id {
                1 => 30.0,
                4 => 20.0,
                5 => fifth,
                RARE => 40.25,
                USED => 40.0,
                _ => 0.0,
            };
            held.items().iter().map(|one| own(one.id)).sum()
        })
    };
    let told = |advice: &Advice| -> Vec<u32> {
        let order = advice.order.iter().copied();
        order.filter(|&id| id != BOOTS).collect()
    };
    let before = advise(
        &shelf,
        &judge(1.0),
        &asked(request(0.0, 500.0, 1.0)),
        &config(),
    );
    assert_eq!(told(&before), [USED, 1, 4]);
    let mut now = asked(later(&before));
    now.situation.enemy_items = 1;
    let after = advise(&shelf, &judge(80.0), &now, &config());
    assert_eq!(told(&after), [USED, 5, 1], "{:?}", after.order);
}
