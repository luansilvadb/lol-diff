//! The same question gets the same answer, and a different fifth of gold rarely changes the
//! first item of the path.

mod common;

use advisor::{advise, Config};
use common::*;

/// The first finished target: basic boots are only a part bought early.
fn first(order: &[u32]) -> Option<u32> {
    order.iter().copied().find(|&id| id != BOOTS)
}

/// Many of the drawn items are nearly equal, so the exact best path itself keeps its first
/// target in only about 78% of these cases; the search must not do worse than about that.
#[test]
fn a_fifth_more_or_less_gold_rarely_changes_the_first_target() {
    let (mut same, mut asked_total) = (0, 0);
    for seed in 1..=40 {
        let (catalog, judge) = drawn(seed);
        let minute = 3.0 + (seed % 5) as f64 * 4.0;
        let base = advise(&catalog, &judge, &request(minute, 400.0, 1.0), &config());
        for factor in [0.8, 1.2] {
            let mut asked = request(minute, 400.0 * factor, 1.0);
            asked.player.earned *= factor;
            let other = advise(&catalog, &judge, &asked, &config());
            same += usize::from(first(&base.order) == first(&other.order));
            asked_total += 1;
        }
    }
    println!("first target unchanged in {same} of {asked_total}");
    assert!(same * 100 >= asked_total * 75, "{same} of {asked_total}");
}

#[test]
fn any_number_of_threads_gives_the_same_answer() {
    for seed in 1..=8 {
        let (catalog, judge) = drawn(seed);
        let asked = request(6.0, 700.0, 1.0);
        let with = |threads| {
            let config = Config {
                threads,
                ..Config::default()
            };
            advise(&catalog, &judge, &asked, &config)
        };
        let one = with(1);
        for threads in [2, 3, 8, 16] {
            assert_eq!(one, with(threads), "seed {seed}, {threads} threads");
        }
    }
}

#[test]
fn equal_paths_are_told_apart_by_the_items_alone() {
    let sheets: Vec<_> = (1..=5).map(|id| item(id, 3000)).collect();
    let judge = sum(&[(1, 5.0), (2, 5.0), (3, 5.0), (4, 5.0), (5, 5.0)]);
    let asked = request(8.0, 0.0, 1.0);
    let forward = advise(&catalog(sheets.clone()), &judge, &asked, &config());
    let mut reversed = sheets;
    reversed.reverse();
    let backward = advise(&catalog(reversed), &judge, &asked, &config());
    assert_eq!(forward, backward);
    assert_eq!(forward.order, [1, 2, 3, 4, 5]);
}

#[test]
fn a_tie_keeps_what_was_recommended() {
    let catalog = catalog(vec![item(1, 3000), item(2, 3000)]);
    let judge = sum(&[(1, 5.0), (2, 5.0)]);
    let mut asked = request(8.0, 0.0, 1.0);
    let mut previous = advise(&catalog, &judge, &asked, &config()).previous;
    previous.order = vec![2, 1];
    // Something happened, so the search does run.
    asked.situation.towers_down = 2;
    asked.previous = Some(previous);
    let answer = advise(&catalog, &judge, &asked, &config());
    assert_eq!(answer.order, [2, 1]);
}
