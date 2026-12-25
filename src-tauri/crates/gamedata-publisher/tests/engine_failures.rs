//! What the sweep calls a failure of the database: a broken answer, an error or a panic.

mod common;

use common::{folder, Robot, Slim};
use engine::EngineError;
use gamedata_publisher::commands::check;
use gamedata_publisher::engine::{check_engine, guarded, Engine, RustEngine};
use gamedata_publisher::report::Outcome;
use gamedata_publisher::Env;
use serde_json::json;

fn reasons(slim: &Slim) -> Vec<String> {
    check_engine(&slim.db(), None).failures.into_iter().map(|failure| failure.reason).collect()
}

#[test]
fn builds_naming_an_item_the_database_lacks_and_empty_builds_are_failures() {
    // Starters are only named when they exist.
    assert_eq!(reasons(&Slim::new().without_items(&["Health Potion"])), Vec::<String>::new());

    let mut boots = Slim::new();
    for item in boots.items.iter_mut().filter(|item| item["category"] == "boots") {
        item["into"] = json!([999999]);
    }
    assert!(reasons(&boots).contains(&"item 999999 is not in the database".to_string()));

    let mut empty = Slim::new();
    empty.items.clear();
    let failures = check_engine(&empty.db(), None).failures;
    assert!(failures.iter().any(|f| f.champion.as_deref() == Some("Ahri") && f.reason == "empty build"));
}

#[test]
fn an_error_of_the_engine_is_one_failure_per_build_not_the_end_of_the_check() {
    let mut slim = Slim::new();
    for tree in slim.runes["trees"].as_array_mut().unwrap() {
        tree["slots"] = json!([]);
    }

    let report = check_engine(&slim.db(), None);

    // Every build fails, and every counter list was still computed.
    assert_eq!(report.total, slim.pairs() * 5 + 5 * 5);
    assert_eq!(report.failures.len() as u32, slim.pairs() * 5);
    assert!(report.failures.iter().all(|f| f.champion.is_some() && f.reason.contains("rune trees")));
}

#[test]
fn a_panic_of_the_engine_is_a_reason_like_an_error() {
    let refused = guarded::<()>(|| Err(EngineError::UnknownChampion("Nobody".into())));
    assert_eq!(refused, Err("Unknown champion Nobody".into()));
    let literal = guarded::<()>(|| panic!("out of range"));
    assert_eq!(literal, Err("the engine panicked: out of range".into()));
    let formatted = guarded::<()>(|| panic!("no row {}", 3));
    assert_eq!(formatted, Err("the engine panicked: no row 3".into()));
}

#[test]
fn a_database_that_does_not_read_has_no_champions_and_says_so() {
    let broken = folder("engine-unreadable");
    std::fs::write(broken.join("champions.json"), "{").unwrap();

    let report = RustEngine.check(&broken, None).unwrap();

    let reasons: Vec<_> = report.failures.iter().map(|f| f.reason.as_str()).collect();
    assert_eq!(reasons, ["no champions"]);
}

#[test]
fn folders_are_loaded_and_compared() {
    let (candidate, published) = (folder("engine-candidate"), folder("engine-published"));
    Slim::new().write(&candidate);
    Slim::new().write(&published);

    let report = RustEngine.check(&candidate, Some(&published)).unwrap();

    assert_eq!((report.failures.len(), report.same_percent), (0, Some(100.0)));
}

#[test]
fn the_robot_holds_a_database_the_real_engine_cannot_build_for() {
    // The items of the small world are no items a build could be made of.
    let robot = Robot::new("real-engine");
    let env = Env {
        site: robot.site(),
        work: robot.folder.join("work"),
        network: &robot.network,
        engine: &RustEngine,
        now: robot.now.get(),
        progress: &|_| {},
    };

    let report = check(&env, &robot.ids).unwrap();

    assert_eq!((report.outcome, report.approvable), (Outcome::Held, false));
    assert_eq!(report.reasons[0].code, "engine-failed");
    assert!(robot.site().index().unwrap().is_none(), "nothing was published");
}
