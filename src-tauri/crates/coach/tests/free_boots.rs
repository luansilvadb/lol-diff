//! Magical Footwear: the free boots of the rune and the ban on buying any before they come.

mod common;

use coach::{advise_with, waits_for_boots, Answer, Item, Lane, Match, Seat, Typical};
use common::{effort, holding, played, world, Draw, World};
use gamedata::gear::Category;

const FOOTWEAR: u32 = 8304;
const BASIC: u32 = 1001;
/// A page with the rune, and the same with another one of its row.
const WITH: [u32; 6] = [8008, 9111, 9104, 8017, FOOTWEAR, 8345];
const WITHOUT: [u32; 6] = [8008, 9111, 9104, 8017, 8321, 8345];

fn is_boots(world: &World, id: u32) -> bool {
    let mut items = world.gear.items.iter();
    let sheet = items.find(|sheet| sheet.id == id);
    let pair = |category| matches!(category, Category::Boots | Category::BootsUpgrade);
    id == BASIC || sheet.is_some_and(|sheet| pair(sheet.category))
}

/// Somebody of the bottom lane, whoever comes out.
fn known(world: &World, minute: f64, runes: [u32; 6]) -> Match {
    let shooters = played(world, "BOTTOM", |c| c.attack_type == "RANGED");
    let who = Draw::new(8304).from(&shooters).clone();
    let mut me = Seat::at(&who, Lane::Bottom);
    me.runes = Some(runes.to_vec());
    Match {
        minute,
        me,
        in_base: true,
        ..Match::default()
    }
}

fn ask(world: &World, known: &Match) -> Answer {
    advise_with(&world.sheets, &world.typical, known, &effort()).expect("a sheet")
}

#[test]
fn the_pair_comes_at_twelve_and_each_takedown_brings_it_45_seconds_sooner() {
    let Some(world) = world() else { return };
    let waits = |takedowns, minute| waits_for_boots(&world.sheets, &WITH, takedowns, minute);
    assert!(waits(0, 0.0) && waits(0, 11.99) && !waits(0, 12.5));
    // Five of them are 3 minutes and 45 seconds.
    assert!(waits(5, 8.24) && !waits(5, 8.75));
    assert!(!waits(40, 1.0));
    assert!(!waits_for_boots(&world.sheets, &WITHOUT, 0, 5.0));
}

#[test]
fn with_the_rune_no_boots_are_bought_before_the_free_pair_comes() {
    let Some(world) = world() else { return };
    for (minute, gold) in [(0.0, 500.0), (2.0, 700.0), (5.0, 1200.0), (9.0, 3500.0)] {
        let mut known = known(world, minute, WITH);
        known.gold = Some(gold);
        known.me.items = Some(Vec::new());
        let answer = ask(world, &known);
        let (order, buy) = (&answer.order, &answer.buy_now.buy);
        assert!(!is_boots(world, order[0]), "{minute} min: {order:?}");
        assert!(!order.contains(&BASIC), "{minute} min: {order:?}");
        assert!(
            !buy.iter().any(|&id| is_boots(world, id)),
            "{minute}: {buy:?}"
        );
        let (_, ready) = answer.boots.expect("a pair in the path");
        assert!(ready.is_none_or(|at| at >= 12.0), "{minute} min: {ready:?}");
    }
}

#[test]
fn takedowns_bring_the_boots_of_the_path_sooner() {
    let Some(world) = world() else { return };
    let ready = |takedowns: u32| {
        let mut known = known(world, 8.0, WITH);
        known.gold = Some(1000.0);
        known.me.items = Some(Vec::new());
        known.me.score = Some([takedowns, 3, 0]);
        ask(world, &known)
    };
    let (none, some) = (ready(0), ready(5));
    let at = |answer: &Answer| answer.boots.and_then(|(_, at)| at).unwrap_or(f64::MAX);
    assert!(at(&none) >= 12.0, "{:?}", none.boots);
    assert!(at(&some) <= at(&none), "{:?} {:?}", some.boots, none.boots);
    // With as many as it takes the pair is there, and nothing keeps from finishing it.
    assert!(waits_for_boots(&world.sheets, &WITH, 5, 8.0));
    assert!(!waits_for_boots(&world.sheets, &WITH, 6, 8.0));
}

#[test]
fn the_free_pair_is_worth_as_much_as_a_bought_one_in_the_recipe() {
    let Some(world) = world() else { return };
    let cost = |runes: [u32; 6]| {
        let mut known = known(world, 13.0, runes);
        known.gold = Some(850.0);
        known.me.items = holding(&[BASIC]);
        ask(world, &known).buy_now
    };
    // The gold at hand is what it is; only what it took to get here is another.
    assert_eq!(cost(WITH).left + cost(WITH).cost, 850.0);
    assert!(!cost(WITH).buy.contains(&BASIC) && !cost(WITHOUT).buy.contains(&BASIC));
}

#[test]
fn the_gold_made_does_not_change_when_the_pair_would_have_come_by_itself() {
    let Some(world) = world() else { return };
    let earned = |minute: f64, runes: [u32; 6], seen: bool| {
        let mut known = known(world, minute, runes);
        known.gold = Some(1000.0);
        // Takedowns brought it, and nobody tells how many any more.
        known.me.items = Some(vec![Item {
            id: BASIC,
            since: Some(8.25),
        }]);
        known.me.shards = seen.then(|| vec![5005, 5008, 5011]);
        ask(world, &known).previous.earned
    };
    for minute in [8.6, 11.95, 12.05] {
        assert_eq!(earned(minute, WITH, true), 1000.0, "{minute}");
        assert_eq!(earned(minute, WITHOUT, true), 1300.0, "{minute}");
    }
    // A page that is only supposed: boots this soon may be those of somebody without the rune.
    assert_eq!(earned(8.6, WITH, false), 1300.0);
}

#[test]
fn without_the_rune_the_score_changes_nothing() {
    let Some(world) = world() else { return };
    let mut known = known(world, 5.0, WITHOUT);
    known.gold = Some(400.0);
    known.me.items = Some(vec![Item {
        id: 1055,
        since: Some(0.0),
    }]);
    let before = ask(world, &known);
    known.me.score = Some([6, 0, 4]);
    assert_eq!(ask(world, &known), before);
}

/// Over the table the app comes with, when there is one.
#[test]
fn no_build_of_the_table_with_the_rune_begins_with_boots() {
    let Some(world) = world() else { return };
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("skipped: no table in resources/data");
        return;
    };
    let table: Typical = serde_json::from_str(&text).expect("a table");
    let lanes = table.builds.iter();
    let all = lanes.flat_map(|(who, lanes)| lanes.values().map(move |build| (who, build)));
    for (who, build) in all.filter(|(_, build)| build.runes.contains(&FOOTWEAR)) {
        let ties = build.ties.iter().map(|tied| &tied.order);
        for order in ties.chain([&build.order]) {
            assert!(!is_boots(world, order[0]), "{who}: {order:?}");
        }
    }
}
