//! What counts as a tried start of a match, in matches made up here: the first purchase and the
//! three stat shards.

use std::collections::BTreeMap;

use coach::tested::{begun, Begun, Outset, Tested, ALL, KEPT};
use coach::Lane;

const BLADE: u32 = 1055;
const RING: u32 = 1056;
const PUP: u32 = 1101;
const LONG_SWORD: u32 = 1036;
/// What may be recommended to begin with, here.
const STARTERS: [u32; 3] = [BLADE, RING, PUP];

const USUAL: [u32; 3] = [5008, 5008, 5001];
const OTHER: [u32; 3] = [5005, 5010, 5011];

type Items<'a> = &'a [(u32, u32)];
type Shards<'a> = &'a [(&'a str, u32)];

fn played(lane: &str, matches: u32, items: Items, shards: Shards) -> Begun {
    let shards = shards
        .iter()
        .map(|&(three, times)| (three.to_string(), times));
    let items: BTreeMap<u32, u32> = items.iter().copied().collect();
    Begun::from([(format!("Ahri|{lane}"), (matches, items, shards.collect()))])
}

fn ahri(counted: &Begun, lane: &str) -> Option<Outset> {
    begun(counted, &STARTERS)["Ahri"].get(lane).cloned()
}

#[test]
fn a_tried_start_is_in_one_match_in_a_hundred_and_in_thirty_of_them() {
    let shards: Shards = &[
        ("5005-5010-5011", 100),
        ("5007-5008-5001", 99),
        ("5008-5008-5001", 9_801),
    ];
    let many = played("MIDDLE", 10_000, &[(BLADE, 99), (RING, 100)], shards);
    let found = ahri(&many, "MIDDLE").expect("played enough");
    assert_eq!(
        (found.items, found.shards),
        (vec![RING], vec![OTHER, USUAL])
    );
    let shards: Shards = &[("5005-5010-5011", 29), ("5008-5008-5001", 30)];
    let few = played("MIDDLE", 2_000, &[(BLADE, 30), (RING, 29)], shards);
    let found = ahri(&few, "MIDDLE").expect("played enough");
    assert_eq!((found.items, found.shards), (vec![BLADE], vec![USUAL]));
}

#[test]
fn how_often_a_start_is_played_says_no_more_than_that_it_was_tried() {
    let of = |rare: u32| {
        let shards = [("5005-5010-5011", rare), ("5008-5008-5001", 10_000 - rare)];
        let items = [(BLADE, rare), (RING, 10_000 - rare)];
        ahri(&played("MIDDLE", 10_000, &items, &shards), "MIDDLE").expect("played enough")
    };
    assert_eq!(of(100), of(5_000));
}

/// Three that are each tried, and never by the same person, are no page.
#[test]
fn the_three_shards_are_tried_together_and_in_the_order_of_the_rows() {
    let shards: Shards = &[("5005-5010-5011", 5_000), ("5008-5008-5001", 5_000)];
    let found = ahri(&played("TOP", 10_000, &[], shards), "TOP").expect("played enough");
    assert_eq!(found.shards, [OTHER, USUAL]);
    assert!(!found.shards.contains(&[5008, 5010, 5011]));
}

#[test]
fn a_lane_with_few_matches_begins_by_those_of_all_lanes() {
    let lanes = |middle: u32| {
        let mut all = played(
            "MIDDLE",
            middle,
            &[(RING, middle)],
            &[("5008-5008-5001", middle)],
        );
        let top: Shards = &[("5005-5010-5011", 5_000)];
        all.extend(played("TOP", 5_000, &[(BLADE, 5_000)], top));
        all
    };
    let own = ahri(&lanes(1_500), "MIDDLE").expect("played enough");
    assert_eq!((own.items, own.shards), (vec![RING], vec![USUAL]));
    assert_eq!(ahri(&lanes(1_499), "MIDDLE"), None);
    let whole = ahri(&lanes(1_499), ALL).expect("always there");
    assert_eq!(
        (whole.items, whole.shards),
        (vec![BLADE, RING], vec![OTHER, USUAL])
    );
}

#[test]
fn a_plain_part_is_no_start_and_shards_that_are_not_three_are_none() {
    let shards: Shards = &[
        ("", 2_000),
        ("5008-5008", 2_000),
        ("5008-5008-9", 2_000),
        ("5008-5008-5001", 2_000),
    ];
    let found = played("TOP", 8_000, &[(LONG_SWORD, 8_000), (BLADE, 8_000)], shards);
    let found = ahri(&found, "TOP").expect("played enough");
    assert_eq!((found.items, found.shards), (vec![BLADE], vec![USUAL]));
}

/// About 75 bytes a list: two or three items, seven sets of shards and the names they go under. Half
/// as much again would say that more than what was tried got in.
#[test]
fn the_starts_kept_with_the_code_are_few_and_read_as_they_were_written() {
    let table: Tested = serde_json::from_str(KEPT).expect("the table reads");
    let text = serde_json::to_string(&table.outset).expect("lists are JSON");
    assert!(text.len() < 36_000, "{} bytes of starts", text.len());
    let again: BTreeMap<String, BTreeMap<String, Outset>> =
        serde_json::from_str(&text).expect("what was just written");
    assert_eq!(again, table.outset);
}

#[test]
fn a_table_from_before_the_starts_refuses_none() {
    let table: Tested = serde_json::from_str(r#"{"players": 10}"#).expect("an older table");
    assert_eq!(table.outset("Ahri", Lane::Middle), None);
}
