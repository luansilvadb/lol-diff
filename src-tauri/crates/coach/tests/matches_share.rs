//! How much of the raw defense of a bag is to be counted, over made-up bags.

mod common;

use coach::matches::{share, Bag, Equal, Pieces};
use common::bags::{bag, chance};
use common::{Draw, LANES};

/// Bags in which a second of raw defense wins `defense` points and any other second `rest`.
fn made(defense: f64, rest: f64) -> Vec<Bag> {
    let mut draw = Draw::new(9);
    let mut all = Vec::new();
    for game in 0..3000 {
        for at in 0..10 {
            let seconds: [f64; 3] = std::array::from_fn(|_| 10.0 * chance(&mut draw));
            let [hard, sharp, does] = seconds;
            let points = 50.0 + defense * hard + rest * (sharp + does);
            let won = (draw.below(10_000) as f64) < 100.0 * points;
            let mut bag = bag(game, 14.0, won);
            bag.lane = LANES[at % 5].0;
            bag.value = Pieces {
                team: hard + sharp + does,
                defense: hard,
                damage: sharp,
                ..Pieces::default()
            };
            all.push(bag);
        }
    }
    all
}

#[test]
fn it_is_found_in_who_wins() {
    for part in [0.0, 0.5, 1.0] {
        let all = made(part * 1.5, 1.5);
        let all: Vec<&Bag> = all.iter().collect();
        for equal in Equal::ALL {
            let found = share(&all, equal).expect("the rest wins matches");
            assert!(
                (found.mean - part).abs() < 1.5 * found.doubt,
                "{part}: {found:?}"
            );
            assert!(found.doubt < 0.25, "{found:?}");
        }
    }
}

#[test]
fn it_is_not_told_when_nothing_else_wins() {
    let all = made(1.0, -1.0);
    let all: Vec<&Bag> = all.iter().collect();
    assert_eq!(share(&all, Equal::Purse), None);
}
