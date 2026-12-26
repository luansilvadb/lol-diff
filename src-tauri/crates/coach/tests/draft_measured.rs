//! The table of pairs as the fights give it, for a few champions with builds written by hand.

mod common;

use coach::draft::{measure, DraftTable};
use coach::{Build, Extra, Typical};
use common::{world, LANES};
use gamedata::Champion;

/// The first two champions of each lane that have a sheet, both standing for it.
fn usual(champions: &[Champion], order: &[u32]) -> Typical {
    let mut out = Typical { patch: "16.1".into(), ..Typical::default() };
    for role in gamedata::ROLES {
        let plays = |c: &&Champion| c.positions.first().is_some_and(|first| first == role);
        for champion in champions.iter().filter(plays).take(2) {
            let build = Build { order: order.to_vec(), start: vec![1054], ..Build::default() };
            let lanes = out.builds.entry(champion.id.clone()).or_default();
            lanes.insert(role.to_string(), build);
            let cast = out.cast.entry(role.to_string()).or_default();
            cast.push(Extra { champion: champion.id.clone(), share: 0.5 });
        }
    }
    out
}

fn numbers(table: &DraftTable, rows: &str) -> Vec<Vec<i64>> {
    let value = serde_json::to_value(table).expect("a table is JSON");
    serde_json::from_value(value[rows].clone()).expect("rows of whole numbers")
}

#[test]
fn every_pair_is_fought_once_and_told_from_both_sides() {
    let Some(world) = world() else { return };
    let usual = usual(&world.champions, &[3078, 3047, 3053]);
    let table = measure(&world.sheets, &usual, 4);
    assert_eq!((table.picks.len(), table.is_whole()), (2 * LANES.len(), true));
    assert_eq!(table, measure(&world.sheets, &usual, 1), "whoever does the work, it is the same");
    let text = serde_json::to_string(&table).expect("a table is JSON");
    assert_eq!(serde_json::from_str::<DraftTable>(&text).expect("what was just written"), table);

    let against = numbers(&table, "against");
    for (me, one) in table.picks.iter().enumerate() {
        for (them, other) in table.picks.iter().enumerate() {
            let (mine, theirs) = (against[me][3 * them], against[them][3 * me]);
            if one.lane == other.lane && me != them {
                assert_eq!(mine, -theirs, "{} and {} in the lane", one.champion, other.champion);
            }
            let bottom = |lane: &str| lane == "BOTTOM" || lane == "SUPPORT";
            let met = one.lane == other.lane || (bottom(&one.lane) && bottom(&other.lane));
            assert!(met || mine == 0, "{} never meets {} in a lane", one.champion, other.champion);
        }
    }
}

#[test]
fn whoever_brings_items_is_worth_more_than_whoever_brings_none() {
    let Some(world) = world() else { return };
    let mut usual = usual(&world.champions, &[3078, 3047, 3053]);
    let first = usual.cast["TOP"][0].champion.clone();
    let base = |usual: &Typical| {
        let table = measure(&world.sheets, usual, 4);
        let me = table.picks.iter().position(|pick| pick.champion == first && pick.lane == "TOP");
        numbers(&table, "base")[me.expect("a pick")].iter().sum::<i64>()
    };
    let armed = base(&usual);
    let lanes = usual.builds.get_mut(&first).expect("a build");
    lanes.get_mut("TOP").expect("in the top lane").order.clear();
    assert!(armed > base(&usual), "{first}");
}
