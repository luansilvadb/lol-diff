//! The table of usual builds: read back as it was written, whatever its age, and legal in full.

mod common;

use coach::tested::{first_ability, keystone};
use coach::{Build, Lane, Page, Typical};
use common::mixes::finished_first;
use common::rules::{check_order, check_page};
use common::tries::{finished, large};
use common::{world, World, LANES};

/// As the table was before it told how abilities are ranked up, how deadly fights are, or which
/// orders tie.
const OLD: &str = r#"{
    "patch": "16.1",
    "cast": {"TOP": [{"champion": "Darius", "share": 1.0}]},
    "builds": {"Darius": {"TOP": {
        "start": [1055], "order": [3078, 3047], "runes": [8010], "shards": [5008], "spells": [4, 12]
    }}},
    "ranks": {"Darius": [[1, 0, 0, 0], [1, 1, 0, 0]]}
}"#;

#[test]
fn a_table_from_before_is_still_read() {
    let table: Typical = serde_json::from_str(OLD).expect("an old table");
    let build = &table.builds["Darius"]["TOP"];
    assert_eq!(build.order, [3078, 3047]);
    assert_eq!((build.skills.as_str(), build.ties.len()), ("", 0));
    assert_eq!((table.deadly, table.tested), (None, None));
}

#[test]
fn a_table_is_read_as_it_was_written() {
    let mut table: Typical = serde_json::from_str(OLD).expect("an old table");
    let builds = table.builds.get_mut("Darius").expect("Darius");
    builds.get_mut("TOP").expect("in the top lane").skills = "QWEQQRQWQWRWWEERE".to_string();
    let text = serde_json::to_string(&table).expect("a table is JSON");
    assert!(text.contains("skills"));
    let again: Typical = serde_json::from_str(&text).expect("what was just written");
    assert_eq!(again, table);
}

/// Whether Flash was tried with a champion. All that a build has must have been, when the table says.
fn check_tried(world: &World, table: &Typical, who: &str, lane: Lane, build: &Build) -> bool {
    let rule = table.tested.as_ref();
    let Some((rule, tried)) = rule.and_then(|rule| Some((rule, rule.tried(who, lane)?))) else {
        return true;
    };
    let finished = finished(world);
    // What only whoever makes the same choices tried, in a style too rare for the lane to count.
    let made = [
        build.runes.first().map(|&id| keystone(id)),
        finished_first(&build.skills).map(first_ability),
    ];
    let own = rule.choices(who, lane).map(|choices| &choices.own);
    let own = |id: &u32| {
        let mut mine = made.iter().flatten().filter_map(|made| own?.get(made));
        mine.any(|items| items.contains(id))
    };
    let known = |id: &u32| tried.items.contains(id) || own(id) || rule.is_new(*id);
    let right = |id: &u32| !finished.contains(id) || known(id);
    assert!(build.order.iter().all(right), "{who}: {:?}", build.order);
    let orders = [&build.order].into_iter();
    for order in orders.chain(build.ties.iter().map(|tied| &tied.order)) {
        let places = large(world, order)
            .into_iter()
            .zip([&tried.first, &tried.second]);
        let mut wrong = places.filter(|(id, there)| !there.contains(id) && !rule.is_new(*id));
        assert_eq!(wrong.next(), None, "{who}: {order:?}");
        let worn = |id: &u32| !tried.unworn.contains(id);
        assert!(order.iter().all(worn), "{who}: {order:?}");
        let goes = |&id: &u32| tried.apart.goes(id, order);
        assert!(order.iter().all(goes), "{who}: {order:?}");
    }
    // A support is given its first item, and no count has it.
    let begins = rule.outset(who, lane).expect("as many as were tried");
    let given = lane == Lane::Support;
    let bought = |id: &u32| given || begins.items.contains(id);
    assert!(build.start.iter().all(bought), "{who}: {:?}", build.start);
    let shards = |three: &[u32; 3]| build.shards == three;
    assert!(
        begins.shards.iter().any(shards),
        "{who}: {:?}",
        build.shards
    );
    assert!(
        build.runes.iter().all(|id| tried.runes.contains(id)),
        "{who}: {:?}",
        build.runes
    );
    assert!(
        build.spells.iter().all(|id| tried.spells.contains(id)),
        "{who}: {:?}",
        build.spells
    );
    tried.spells.contains(&4)
}

/// Over the table the app comes with, when there is one.
#[test]
fn every_build_of_the_table_is_one_the_game_accepts() {
    let Some(world) = world() else { return };
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let table = std::fs::read_to_string(path).ok();
    let table: Option<Typical> = table.and_then(|text| serde_json::from_str(&text).ok());
    let builds = |table: &Typical| {
        table
            .builds
            .values()
            .flat_map(|all| all.values().cloned())
            .collect()
    };
    let all: Vec<coach::Build> = table.as_ref().map(builds).unwrap_or_default();
    if all.iter().all(|build| build.skills.is_empty()) {
        eprintln!("skipped: no table with whole pages in resources/data");
        return;
    }
    let table = table.expect("a table with builds");
    for champion in &world.champions {
        let lanes = table.builds.get(&champion.id);
        let lanes = lanes.unwrap_or_else(|| panic!("{} is not in the table", champion.id));
        for (lane, build) in lanes {
            let at = |&&(_, name): &&(Lane, &str)| name == lane;
            let lane = LANES.iter().find(at).expect("one of the five").0;
            let flash = check_tried(world, &table, &champion.id, lane, build);
            let tree = |id: u32| {
                world
                    .gear
                    .runes
                    .iter()
                    .find(|r| r.id == id)
                    .map_or(0, |r| r.tree)
            };
            let page = Page {
                trees: [tree(build.runes[0]), tree(build.runes[5])],
                runes: build.runes.clone(),
                shards: build.shards.clone(),
                spells: build.spells.clone(),
            };
            check_page(world, &champion.id, lane, &page, flash);
            check_order(champion, &build.skills);
        }
    }
}
