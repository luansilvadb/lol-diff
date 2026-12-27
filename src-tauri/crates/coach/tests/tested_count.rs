//! What counts as tried, in matches of champions made up here.

use std::collections::BTreeMap;

use advisor::Apart;
use coach::tested::{self, Counted, Tested, Together, Tried, ALL};
use coach::Lane;

type Times<'a> = &'a [(u32, u32)];

/// Matches of `who` in a lane, and how many of them had each item, wherever it was in the build.
fn played(who: &str, matches: u32, items: &[(u32, u32)]) -> Counted {
    begun(who, matches, items, &[], &[])
}

/// The same with how many had each as the first item, and as the second.
fn begun(who: &str, matches: u32, items: Times, first: Times, second: Times) -> Counted {
    let [items, first, second] =
        [items, first, second].map(|times| times.iter().copied().collect());
    let none = BTreeMap::new;
    let of = (matches, items, none(), none(), first, second);
    Counted::from([(who.to_string(), of)])
}

/// Of items 1 to 9, those tried with Ahri in the middle.
fn tried(table: &Tested) -> &[u32] {
    &ahri(table).items
}

fn ahri(table: &Tested) -> &Tried {
    let tried = table.tried("Ahri", Lane::Middle);
    tried.expect("she was played")
}

const FINISHED: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
const BOOTS: [u32; 3] = [3006, 3009, 3020];

fn count(counted: &Counted, finished: &[u32]) -> Tested {
    tested::count(counted, &Together::new(), finished, &BOOTS)
}

#[test]
fn tried_is_one_match_in_a_hundred_and_thirty_of_them() {
    let many = played("Ahri|MIDDLE", 10_000, &[(1, 100), (2, 99), (3, 9_000)]);
    assert_eq!(tried(&count(&many, &FINISHED)), [1, 3]);
    // One in a hundred of these would be twenty.
    let few = played("Ahri|MIDDLE", 2_000, &[(1, 29), (2, 30)]);
    assert_eq!(tried(&count(&few, &FINISHED)), [2]);
}

#[test]
fn a_lane_played_too_little_goes_by_all_of_them() {
    let lanes = |middle: u32| {
        let mut all = played("Ahri|MIDDLE", middle, &[(1, 700)]);
        all.extend(played("Ahri|TOP", 5_000, &[(2, 700)]));
        count(&all, &FINISHED)
    };
    let enough = lanes(1_500);
    assert_eq!(tried(&enough), [1]);
    assert_eq!(enough.champions["Ahri"].len(), 3, "both lanes and {ALL}");
    let few = lanes(1_499);
    assert_eq!(tried(&few), [1, 2]);
    // One she was never met in is no different.
    let jungle = few.tried("Ahri", Lane::Jungle).expect("by all lanes");
    assert_eq!(jungle.items, [1, 2]);
}

#[test]
fn an_item_is_new_until_three_thousand_matches_had_it() {
    let mut all = played("Ahri|MIDDLE", 10_000, &[(1, 2_000), (2, 2_000)]);
    all.extend(played("Zed|MIDDLE", 10_000, &[(1, 999), (2, 1_000)]));
    let table = count(&all, &[1, 2, 3]);
    assert_eq!(table.new, [1, 3]);
    assert!(table.is_new(1) && !table.is_new(2) && table.is_new(3));
    assert!(table.is_new(4), "it came after the count");
    assert_eq!(table.players, 20_000);
}

#[test]
fn an_item_tried_only_later_on_is_not_one_to_begin_with() {
    let items = [(1, 9_000), (2, 9_000), (3, 9_000)];
    let lane = |lane: &str, matches: u32, first: Times| {
        begun(lane, matches, &items, first, &[(2, 100), (3, 99)])
    };
    let table = count(
        &lane("Ahri|MIDDLE", 10_000, &[(1, 99), (2, 100)]),
        &FINISHED,
    );
    let (first, second) = (&ahri(&table).first, &ahri(&table).second);
    assert_eq!((&first[..], &second[..]), (&[2][..], &[2][..]));
    // Too few of one lane to tell: by all of them, 3 is one in a hundred and thirty of them.
    let mut few = lane("Ahri|MIDDLE", 1_000, &[(1, 900), (3, 10)]);
    few.extend(lane("Ahri|TOP", 2_000, &[(3, 20)]));
    assert_eq!(ahri(&count(&few, &FINISHED)).first, [1, 3]);
}

#[test]
fn boots_hardly_anybody_wears_are_told_of_unless_they_are_new_to_all() {
    let mut all = played("Ahri|MIDDLE", 10_000, &[(3006, 99), (3020, 9_000)]);
    all.extend(played("Zed|MIDDLE", 10_000, &[(3006, 5_000), (3009, 10)]));
    let table = count(&all, &FINISHED);
    assert_eq!(ahri(&table).unworn, [3006]);
    let zed = table.tried("Zed", Lane::Middle).expect("he was played");
    assert_eq!(zed.unworn, [3020]);
}

/// A table of before says nothing of places or boots, and refuses none.
#[test]
fn a_list_is_read_as_it_was_written_and_so_is_an_older_one() {
    let tried = Tried {
        items: vec![1, 2, 3, 4],
        first: vec![1, 3],
        second: vec![3, 4],
        runes: vec![8],
        spells: vec![4, 12],
        unworn: vec![3006],
        apart: Apart::default(),
    };
    let text = serde_json::to_string(&tried).expect("lists are JSON");
    assert_eq!(text, "[[2],[8],[4,12],[1],[3],[4],[3006]]");
    let again: Tried = serde_json::from_str(&text).expect("what was just written");
    assert_eq!(again, tried);
    let old: Tried = serde_json::from_str("[[1,2],[8],[4]]").expect("an older list");
    assert_eq!((&old.items[..], &old.runes[..]), (&[1, 2][..], &[8][..]));
    let silent = [&old.first, &old.second, &old.unworn];
    assert!(silent.iter().all(|list| list.is_empty()));
    assert_eq!(old.apart, Apart::default());
    // Each item comes once with all that do not go with it.
    let split = Tried {
        apart: Apart([(1, 2), (1, 4), (3, 4)].into()),
        ..tried
    };
    let text = serde_json::to_string(&split).expect("lists are JSON");
    assert!(text.ends_with(",[3006],[1,2,4],[3,4]]"), "{text}");
    let again: Tried = serde_json::from_str(&text).expect("what was just written");
    assert_eq!(again, split);
}

#[test]
fn only_finished_items_are_told_of() {
    let boots = 3_006;
    let table = count(
        &played("Ahri|MIDDLE", 10_000, &[(1, 9_000), (boots, 9_000)]),
        &FINISHED,
    );
    assert_eq!(tried(&table), [1]);
}

#[test]
fn a_champion_nobody_played_is_not_in_it() {
    let table = count(&played("Ahri|MIDDLE", 10_000, &[]), &FINISHED);
    assert_eq!(table.tried("Zed", Lane::Middle), None);
}
