//! Each rule about the table of usual builds: broken, nobody gets it.

mod common;

use gamedata_publisher::validate::Database;
use serde_json::json;

use common::Sample;

fn hard(sample: &Sample, edit: impl FnOnce(&mut Database)) -> Vec<String> {
    let mut db = sample.database();
    edit(&mut db);
    sample.hard(&db)
}

#[test]
fn every_champion_has_a_usual_build_where_it_is_played() {
    let sample = Sample::new("typical-builds");
    let broken = ["table-broken"];
    assert_eq!(hard(&sample, |_| {}), [""; 0]);
    assert_eq!(hard(&sample, |db| drop(db.typical["builds"].as_object_mut().unwrap().remove("C00"))), broken);
    let rates = |db: &mut Database, rate: f64| {
        db.champions[0].position_rates = Some([("TOP".to_string(), 90.0), ("SUPPORT".to_string(), rate)].into_iter().collect());
        db.typical["builds"]["C00"].as_object_mut().unwrap().retain(|lane, _| lane == "TOP");
    };
    // In fewer games than one in a hundred the build of another lane will do.
    assert_eq!(hard(&sample, |db| rates(db, 0.9)), [""; 0]);
    assert_eq!(hard(&sample, |db| rates(db, 1.0)), broken);
    assert_eq!(hard(&sample, |db| db.typical["builds"]["C00"]["TOP"]["order"] = json!([])), broken);
}

#[test]
fn a_table_names_only_what_the_database_has() {
    let sample = Sample::new("typical-names");
    for field in ["start", "order", "runes", "shards", "spells"] {
        let codes = hard(&sample, |db| db.typical["builds"]["C00"]["TOP"][field] = json!([999_999]));
        assert_eq!(codes, ["table-broken"], "{field}");
    }
    let tied = hard(&sample, |db| {
        db.typical["builds"]["C00"]["TOP"]["ties"] = json!([{ "order": [999_999], "share": 0.5 }]);
    });
    assert_eq!(tied, ["table-broken"]);
}

#[test]
fn somebody_stands_for_every_lane_and_the_table_reads() {
    let sample = Sample::new("typical-cast");
    assert_eq!(hard(&sample, |db| db.typical["cast"]["JUNGLE"] = json!([])), ["table-broken"]);
    assert_eq!(hard(&sample, |db| db.typical = json!({ "builds": 3 })), ["unreadable"]);
}
