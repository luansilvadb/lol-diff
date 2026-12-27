//! What it takes to say that two things do not go together, in matches of a champion made up here.

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{count, first_ability, keystone, Choices, Counted, Tested, Together, ALL};
use coach::Lane;

const ITEMS: [u32; 5] = [1, 2, 3, 4, 5];
const BOOTS: [u32; 2] = [31, 32];
const RUNES: [u32; 2] = [8005, 8112];

/// Ahri in a lane: how many of her `matches` had each thing, and each two of them.
fn table(lane: &str, matches: u32, seen: &[(&str, u32)]) -> Tested {
    let of = |kind: char| -> BTreeMap<u32, u32> {
        let named = seen.iter().filter(|(name, _)| !name.contains('+'));
        let ids = named.filter_map(|(name, times)| Some((name.strip_prefix(kind)?, times)));
        ids.map(|(id, &times)| (id.parse().expect("an id"), times))
            .collect()
    };
    let none = BTreeMap::new;
    let key = format!("Ahri|{lane}");
    let counted = Counted::from([
        (
            key.clone(),
            (matches, of('i'), of('k'), none(), none(), none()),
        ),
        // So that nothing is new to everyone.
        (
            "Zed|TOP".to_string(),
            (90_000, many(), none(), none(), none(), none()),
        ),
    ]);
    let mut met: BTreeMap<String, u32> = seen
        .iter()
        .map(|&(name, times)| (name.to_string(), times))
        .collect();
    met.insert("n".to_string(), matches);
    count(&counted, &Together::from([(key, met)]), &ITEMS, &BOOTS)
}

fn many() -> BTreeMap<u32, u32> {
    ITEMS.iter().chain(&BOOTS).map(|&id| (id, 9_000)).collect()
}

/// The pairs of items that do not go together there.
fn apart(matches: u32, seen: &[(&str, u32)]) -> Vec<(u32, u32)> {
    let table = table("MIDDLE", matches, seen);
    let lanes = &table.champions["Ahri"];
    assert_eq!(lanes[ALL].apart, Apart::default(), "of a lane or of none");
    let lane = lanes.get("MIDDLE");
    lane.map_or(Vec::new(), |lane| lane.apart.0.iter().copied().collect())
}

fn choices(table: &Tested, lane: Lane) -> Vec<(u32, u32)> {
    let choices = table.choices("Ahri", lane);
    let choices = choices.map(|choices| choices.apart.0.iter().copied());
    choices.expect("counted").collect()
}

#[test]
fn two_items_that_meet_in_less_than_a_quarter_of_what_chance_brings_do_not_go_together() {
    // By chance alone 1 would have met each of the others in 1,000 matches, and 2 met 3 in 400.
    let seen = [
        ("i1", 5_000),
        ("i2", 2_000),
        ("i3", 2_000),
        ("i1+i3", 250),
        ("i3+i2", 100),
    ];
    assert_eq!(
        apart(10_000, &[&seen[..], &[("i2+i1", 249)]].concat()),
        [(1, 2)]
    );
    // One that is not written down never happened.
    assert_eq!(apart(10_000, &seen), [(1, 2)]);
}

/// Chance leaves none of 4.7 matches less than once in a hundred times, and none of 4.5 more.
#[test]
fn what_nobody_does_together_does_not_go_together_even_in_a_rare_style() {
    let often = [("i1", 1_000), ("i2", 1_000)];
    assert_eq!(apart(100_000, &often), [(1, 2)], "ten by chance");
    let rare = [("i1", 300), ("i2", 157)];
    assert_eq!(apart(10_000, &rare), [(1, 2)], "4.7 by chance");
}

#[test]
fn little_proof_refuses_nothing() {
    let few = |of: u32, both: u32| apart(10_000, &[("i1", 300), ("i2", of), ("i1+i2", both)]);
    assert_eq!(few(150, 0), [], "4.5 by chance, and none is no surprise");
    // One of 6.6 is less than a quarter, and still happens by accident. One of 6.7 does not.
    assert_eq!(few(220, 1), []);
    assert_eq!(few(223, 1), [(1, 2)]);
}

#[test]
fn only_items_that_were_tried_are_told_apart() {
    let seen = [("i1", 9_000), ("i2", 99), ("i3", 100)];
    assert_eq!(apart(10_000, &seen), [(1, 3)]);
}

#[test]
fn a_lane_played_too_little_says_nothing_of_what_goes_together() {
    let seen = [("i1", 700), ("i2", 700), ("k8005", 700), ("s1", 700)];
    assert_eq!(apart(1_500, &seen), [(1, 2)]);
    assert_eq!(apart(1_499, &seen), []);
    assert_eq!(table("MIDDLE", 1_500, &seen).choices.len(), 1);
    assert!(table("MIDDLE", 1_499, &seen).choices.is_empty());
}

#[test]
fn boots_go_with_items_by_the_same_rule_but_where_nobody_sees_them() {
    let seen = [
        ("i1", 5_000),
        ("i31", 5_000),
        ("i32", 5_000),
        ("i1+i32", 2_500),
    ];
    let pairs = |lane: &str| {
        table(lane, 10_000, &seen).champions["Ahri"][lane]
            .apart
            .clone()
    };
    assert_eq!(pairs("MIDDLE"), Apart([(1, 31)].into()));
    // The quest of the lane keeps them out of the inventory a match ends with.
    assert_eq!(pairs("BOTTOM"), Apart::default());
}

#[test]
fn a_keystone_and_the_ability_finished_first_go_with_items_and_with_each_other_by_the_same_rule() {
    let seen = [
        ("i1", 5_000),
        ("i2", 5_000),
        ("k8005", 5_000),
        ("k8112", 90),
        ("s1", 5_000),
        ("s3", 5_000),
        ("i1+k8005", 2_500),
        ("i1+s1", 2_500),
        ("i2+s1", 2_500),
        ("i2+s3", 2_500),
        ("k8005+s3", 2_500),
    ];
    let found = choices(&table("MIDDLE", 10_000, &seen), Lane::Middle);
    let [often, rare] = RUNES.map(keystone);
    let [first, third] = [0, 2].map(first_ability);
    let mut right = vec![(2, often), (1, third), (first, often)];
    right.sort_unstable();
    assert_eq!(found, right);
    // One that hardly anybody brings refuses nothing.
    assert!(found.iter().all(|pair| pair.1 != rare && pair.0 != rare));
}

/// Three hundred of twenty thousand play her in a way of their own: of its items only one is seen
/// often enough in the lane.
#[test]
fn a_rare_style_with_no_whole_build_keeps_the_items_of_whoever_plays_it() {
    let seen = [
        ("i1", 9_000),
        ("i2", 250),
        ("i3", 150),
        ("i4", 29),
        ("k8005", 300),
        ("i2+k8005", 250),
        ("i3+k8005", 150),
        ("i4+k8005", 29),
    ];
    let table = table("MIDDLE", 20_000, &seen);
    assert_eq!(table.champions["Ahri"]["MIDDLE"].items, [1, 2]);
    let Choices { own, apart } = &table.choices["Ahri"]["MIDDLE"];
    assert_eq!(own[&keystone(8005)], [3], "in thirty matches at least");
    assert!(apart.0.contains(&(1, keystone(8005))));
}

#[test]
fn choices_are_read_as_they_were_written() {
    let pairs = [
        (3_006, keystone(8005)),
        (first_ability(1), keystone(8112)),
        (8_010, first_ability(0)),
    ];
    let all = Choices {
        apart: Apart(pairs.into()),
        own: BTreeMap::from([(keystone(8005), vec![1, 2]), (first_ability(2), vec![3])]),
    };
    let text = serde_json::to_string(&all).expect("JSON");
    assert_eq!(text, "[[[1,8010],[8005,3006],[8112,2]],[[3,3],[8005,1,2]]]");
    assert_eq!(
        serde_json::from_str::<Choices>(&text).expect("the same"),
        all
    );
}
