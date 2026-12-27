use std::fs;
use std::path::Path;

use ::engine::screens::{draft_board, roles, DraftRequest, HistoryRequest, RolesRequest};

use super::*;
use crate::database::Published;

#[path = "tests/ahead.rs"]
mod ahead;
#[path = "tests/kept.rs"]
mod kept;

const CHAMPION: &str = r#"{"id":"Garen","key":86,"tags":["Fighter"],"resource":"NONE","info":{},"stats":{},"positions":["TOP"],
    "positionRates":null,"archetypes":[],"damageType":"AD","attackType":"MELEE","ratings":{},"traits":{},"scaling":
    {"ap":0,"ad":0,"attack":0,"onHit":0,"attackSpeed":0,"crit":0,"critChance":0},"spells":[],"passiveIcon":"","icon":""}"#;
const ITEM: &str = r#"{"id":1001,"nameEn":"Boots","gold":{"base":300,"total":300,"sell":210},"tags":[],"from":[],"into":[],
    "category":"boots","features":{"stats":{},"flags":{},"passives":[]},"icon":""}"#;

/// A base of one champion and one item in a folder of its own.
fn base(name: &str, champions: &str) -> Shown {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-engine").join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("champions.json"), champions).unwrap();
    fs::write(dir.join("items.json"), format!("[{ITEM}]")).unwrap();
    let files = vec!["champions.json".to_string(), "items.json".to_string()];
    Shown { dir, release: 3, revision: 1, files }
}

fn showing(shown: Option<Shown>) -> GameData {
    let data = GameData::default();
    data.replace(Published { shown, ..Published::default() });
    data
}

/// For what does not fail: nobody looks at it then.
fn nothing() -> ScreenRequest {
    ScreenRequest::Roles(RolesRequest { teams: Vec::new() })
}

fn ask(host: &EngineHost, data: &GameData) -> Result<Answered<usize>> {
    host.ask(data, nothing, |db| Ok(db.champions().len()))
}

#[test]
fn without_a_base_or_with_a_broken_one_the_error_says_so() {
    let host = EngineHost::default();
    assert!(matches!(ask(&host, &showing(None)), Err(Error::NoDatabase(_))));
    let broken = showing(Some(base("broken", "not json")));
    assert!(matches!(ask(&host, &broken), Err(Error::NoDatabase(_))));
    assert_eq!(host.finished_boots(&base("broken-boots", "[]")), Vec::<u32>::new());
}

#[test]
fn an_answer_names_its_base_and_another_base_is_read() {
    let host = EngineHost::default();
    let mut shown = base("swap", &format!("[{CHAMPION}]"));
    let data = showing(Some(shown.clone()));
    let first = ask(&host, &data).unwrap();
    assert_eq!((first.release, first.revision, first.answer), (3, 1, 1));
    fs::write(shown.dir.join("champions.json"), format!("[{CHAMPION},{CHAMPION}]")).unwrap();
    assert_eq!(ask(&host, &data).unwrap().answer, 1, "the same base is not read again");
    shown.revision = 2;
    data.replace(Published { shown: Some(shown), ..Published::default() });
    let next = ask(&host, &data).unwrap();
    assert_eq!((next.revision, next.answer), (2, 2));
}

#[test]
fn a_refusal_of_the_engine_is_an_error_and_an_unknown_champion_is_not_a_panic() {
    let host = EngineHost::default();
    let data = showing(Some(base("refusal", &format!("[{CHAMPION}]"))));
    let refused = host.ask(&data, nothing, |db| ::engine::builds::Setup::of(db, &Default::default()).map(|_| ()));
    assert!(matches!(refused, Err(Error::Engine(EngineError::UnknownChampion(_)))));
    let draft: DraftRequest = serde_json::from_str(
        r#"{"live":true,"allies":[{"championId":"Nobody","role":"TOP","isMe":true}],"enemies":[{"championId":"Ghost","role":"TOP"}],
            "bans":[],"myRole":"TOP","pool":{},"mastery":{},"pickableIds":[]}"#,
    )
    .unwrap();
    assert!(host.ask(&data, nothing, |db| draft_board(db, &draft, &[])).is_ok());
    let lanes: RolesRequest = serde_json::from_str(r#"{"teams":[[{"cellId":0,"championId":"Nobody","role":null}]]}"#).unwrap();
    assert!(host.ask(&data, nothing, |db| Ok(roles(db, &lanes))).unwrap().answer.teams[0].is_empty());
}

#[test]
fn a_request_learns_from_the_matches_it_names_and_from_no_others() {
    let host = EngineHost::default();
    let upload = |json: &str| serde_json::from_str::<HistoryRequest>(json).unwrap().entries;
    // A record that cannot be read is left out, not the whole history.
    let first = host.history.keep(upload(r#"{"entries":[{"championId":"Garen"},7]}"#));
    assert_eq!(host.history.of(first).unwrap().len(), 1);
    assert!(host.history.of(0).unwrap().is_empty());
    let next = host.history.keep(upload(r#"{"entries":[]}"#));
    assert_ne!(first, next);
    assert!(matches!(host.history.of(first), Err(Error::StaleHistory)));
}

// The order of a request's objects is the order the engine sums and lists in: it must reach the
// engine as written, through the value Tauri parses a command's arguments into.
#[test]
fn the_objects_of_a_request_keep_their_order() {
    let body: serde_json::Value = serde_json::from_str(r#"{"Zed":1,"Ahri":2,"Lux":3}"#).unwrap();
    let map: ::engine::JsMap<u32> = serde_json::from_value(body).unwrap();
    assert_eq!(map.keys().collect::<Vec<_>>(), ["Zed", "Ahri", "Lux"]);
}
