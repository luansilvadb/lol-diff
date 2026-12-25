//! The table of usual builds: read back as it was written, whatever its age, and legal in full.

mod common;

use coach::{Lane, Page, Typical};
use common::rules::{check_order, check_page};
use common::{world, LANES};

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
    assert_eq!(table.deadly, None);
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

/// Over the table that `coach typical` left in `target`, when there is one.
#[test]
fn every_build_of_the_table_is_one_the_game_accepts() {
    let Some(world) = world() else { return };
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/typical/typical.json"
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
        eprintln!("skipped: no table with whole pages in src-tauri/target");
        return;
    }
    let table = table.expect("a table with builds");
    for champion in &world.champions {
        let lanes = table.builds.get(&champion.id);
        let lanes = lanes.unwrap_or_else(|| panic!("{} is not in the table", champion.id));
        for (lane, build) in lanes {
            let at = |&&(_, name): &&(Lane, &str)| name == lane;
            let lane = LANES.iter().find(at).expect("one of the five").0;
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
            check_page(world, &champion.id, lane, &page);
            check_order(champion, &build.skills);
        }
    }
}
