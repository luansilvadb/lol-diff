//! What it takes to say that two items do not go together, in matches of a champion made up here.

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{count, Counted, Pairs, Tried, ALL};
use coach::Lane;

const LANE: &str = "Ahri|MIDDLE";
const ITEMS: [u32; 5] = [1, 2, 3, 4, 5];

/// Ahri in the middle, with each of these items in that many of her `matches`.
fn tried(matches: u32, items: &[(u32, u32)], pairs: &Pairs) -> BTreeMap<String, Tried> {
    let none = BTreeMap::new;
    let items = items.iter().copied().collect();
    let of = (matches, items, none(), none(), none(), none());
    let counted = Counted::from([(LANE.to_string(), of)]);
    let table = count(&counted, pairs, &ITEMS, &[]);
    assert!(table.tried("Ahri", Lane::Middle).is_some());
    table.champions["Ahri"].clone()
}

/// The pairs that do not go together there, `both` being the matches that had two of them.
fn apart(matches: u32, items: &[(u32, u32)], both: &[((u32, u32), u32)]) -> Vec<(u32, u32)> {
    let both = both.iter().map(|&((a, b), times)| (a * 10_000 + b, times));
    let pairs = Pairs::from([(LANE.to_string(), both.collect())]);
    let lanes = tried(matches, items, &pairs);
    assert_eq!(lanes[ALL].apart, Apart::default(), "of a lane or of none");
    let lane = lanes.get("MIDDLE");
    lane.map_or(Vec::new(), |lane| lane.apart.0.iter().copied().collect())
}

#[test]
fn two_items_that_meet_in_less_than_a_quarter_of_what_chance_brings_do_not_go_together() {
    // By chance alone 1 would have met each of the others in 1,000 matches, and 2 met 3 in 400.
    let items = [(1, 5_000), (2, 2_000), (3, 2_000)];
    let both = [((1, 2), 249), ((1, 3), 250), ((2, 3), 100)];
    assert_eq!(apart(10_000, &items, &both), [(1, 2)]);
    // One that is not written down never happened.
    assert_eq!(apart(10_000, &items, &both[1..]), [(1, 2)]);
}

#[test]
fn a_pair_with_little_proof_stays_free() {
    // By chance alone 1 and 2 would have met in 10 matches, and 1 and 3 in 9.9.
    let items = [(1, 1_000), (2, 100), (3, 99)];
    assert_eq!(apart(9_900, &[(1, 990), (2, 100), (3, 99)], &[]), [(1, 2)]);
    assert_eq!(apart(10_000, &items, &[]), [(1, 2)]);
}

#[test]
fn only_items_that_were_tried_are_told_apart() {
    let items = [(1, 9_000), (2, 99), (3, 100)];
    assert_eq!(apart(10_000, &items, &[]), [(1, 3)]);
}

#[test]
fn a_lane_played_too_little_says_nothing_of_what_goes_together() {
    let items = [(1, 700), (2, 700)];
    assert_eq!(apart(1_500, &items, &[]), [(1, 2)]);
    assert_eq!(apart(1_499, &items, &[]), []);
    // Nor does one whose pairs nobody counted.
    let lanes = tried(1_500, &items, &Pairs::new());
    assert_eq!(lanes["MIDDLE"].apart, Apart::default());
}
