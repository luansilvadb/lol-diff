//! What counts as a tried order of the abilities, in matches made up here.

use std::collections::BTreeMap;

use coach::tested::{ranked, Keys, Ranked, Tested, ALL, KEPT};

type Times<'a> = &'a [(u32, u32)];

fn played(lane: &str, matches: u32, [first, pairs, starts]: [Times; 3]) -> Ranked {
    let times = |all: Times| all.iter().copied().collect::<BTreeMap<u32, u32>>();
    let of = (matches, times(first), times(pairs), times(starts));
    Ranked::from([(format!("Ahri|{lane}"), of)])
}

fn ahri(counted: &Ranked, lane: &str) -> Option<Keys> {
    ranked(counted)["Ahri"].get(lane).cloned()
}

#[test]
fn a_tried_order_is_in_one_match_in_a_hundred_and_in_thirty_of_them() {
    let first: Times = &[(1, 9_900), (2, 100)];
    let many = [
        first,
        &[(12, 9_801), (13, 99), (21, 100)],
        &[(123, 9_801), (132, 100), (213, 99)],
    ];
    let keys = ahri(&played("MIDDLE", 10_000, many), "MIDDLE").expect("played enough");
    assert_eq!((keys.pairs, keys.starts), (vec![12, 21], vec![123, 132]));
    let few = [
        &[(1, 2_000)][..],
        &[(12, 1_900), (13, 29)],
        &[(123, 1_970), (132, 30)],
    ];
    let keys = ahri(&played("MIDDLE", 2_000, few), "MIDDLE").expect("played enough");
    assert_eq!((keys.pairs, keys.starts), (vec![12], vec![123, 132]));
}

/// Fewer matches last until a second one is finished, and among those it may look common.
#[test]
fn two_abilities_were_tried_only_if_finishing_the_first_of_them_first_was() {
    let of = |second: u32| {
        let first = [(1, 10_000 - second), (2, second)];
        let counted = played(
            "MIDDLE",
            10_000,
            [&first, &[(12, 900), (21, 60)], &[(123, 10_000)]],
        );
        ahri(&counted, "MIDDLE").expect("played enough").pairs
    };
    assert_eq!((of(100), of(99)), (vec![12, 21], vec![12]));
}

#[test]
fn a_lane_with_few_matches_goes_by_those_of_all_lanes() {
    let lanes = |middle: u32| {
        let of = [&[(1, middle)][..], &[(12, middle)], &[(123, middle)]];
        let mut all = played("MIDDLE", middle, of);
        all.extend(played(
            "TOP",
            5_000,
            [&[(3, 5_000)], &[(31, 5_000)], &[(321, 5_000)]],
        ));
        all
    };
    let own = ahri(&lanes(1_500), "MIDDLE").expect("played enough");
    assert_eq!((own.pairs, own.starts), (vec![12], vec![123]));
    assert_eq!(ahri(&lanes(1_499), "MIDDLE"), None);
    let whole = ahri(&lanes(1_499), ALL).expect("always there");
    assert_eq!((whole.pairs, whole.starts), (vec![12, 31], vec![123, 321]));
}

/// About 45 bytes a list: two or three orders, five starts and the names they go under. Twice as
/// much would say that more than what was tried got in.
#[test]
fn the_orders_kept_with_the_code_are_few_and_never_empty() {
    let table: Tested = serde_json::from_str(KEPT).expect("the table reads");
    let text = serde_json::to_string(&table.skills).expect("lists are JSON");
    assert!(text.len() < 24_000, "{} bytes of orders", text.len());
    assert!(table.champions.keys().eq(table.skills.keys()));
    for (champion, lanes) in &table.skills {
        assert!(lanes.contains_key(ALL), "{champion}");
        for keys in lanes.values() {
            assert!(
                !keys.pairs.is_empty() && !keys.starts.is_empty(),
                "{champion}: {keys:?}"
            );
            assert!(
                keys.starts.iter().all(|start| (111..=444).contains(start)),
                "{champion}"
            );
        }
    }
}

#[test]
fn a_table_from_before_the_orders_refuses_none() {
    let table: Tested = serde_json::from_str(r#"{"players": 10}"#).expect("an older table");
    assert_eq!(table.keys("Ahri", coach::Lane::Middle), None);
}
