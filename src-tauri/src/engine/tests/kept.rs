//! What is kept when the engine fails at a screen outside of the fights.

use std::path::PathBuf;

use ::engine::plan::ItemSeat;
use serde_json::Value;

use super::*;

const BOOK: [(&str, &str); 3] = [
    ("kits.json", "{}"),
    ("gear.json", r#"{"patch":"16.24","items":[],"runes":[],"shards":[],"spells":[]}"#),
    ("typical.json", r#"{"patch":"16.24","cast":{},"builds":{},"ranks":{}}"#),
];

/// A host over a base with sheets, and the folder its failures go to.
fn failing(name: &str) -> (EngineHost, GameData, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-kept").join(name);
    let _ = fs::remove_dir_all(&root);
    let mut shown = base(name, &format!("[{CHAMPION}]"));
    for (file, text) in BOOK {
        fs::write(shown.dir.join(file), text).unwrap();
        shown.files.push(file.to_string());
    }
    (EngineHost::new(&root, "1.2.3".into()), showing(Some(shown)), root.join(failures::FOLDER))
}

/// The only file there: its text, what it says and what the screen asked.
fn only(folder: &Path) -> (String, Value, ScreenRequest) {
    let mut files = fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
    let text = fs::read_to_string(files.next().unwrap()).unwrap();
    assert!(files.next().is_none());
    let (said, asked) = (serde_json::from_str(&text).unwrap(), serde_json::from_str(&text).unwrap());
    (text, said, asked)
}

fn fails<T>() -> Told<T> {
    panic!("no such lane")
}

fn said<T>(answer: Result<Answered<T>>) -> String {
    match answer {
        Err(Error::NoAnswer(said)) => said,
        _ => panic!("it did not fail"),
    }
}

#[test]
fn a_failed_draft_is_kept_with_the_matches_it_learned_from() {
    let (host, data, folder) = failing("draft");
    let asked = || {
        let request = r#"{"live":true,"allies":[],"enemies":[{"championId":"Garen","role":"TOP"}],"bans":[],"myRole":"TOP","pool":{},
            "mastery":{"86":234567},"pickableIds":[86],"history":1}"#;
        let history = r#"[{"id":"BR1_3141592653","championId":"Garen","win":true}]"#;
        ScreenRequest::Draft { request: serde_json::from_str(request).unwrap(), history: serde_json::from_str(history).unwrap() }
    };
    assert!(said(host.ask(&data, asked, |_| fails::<()>())).contains("no such lane"));
    let (text, kept, asked) = only(&folder);
    assert!(kept["error"].as_str().unwrap().contains("no such lane"));
    assert_eq!((kept["app"].as_str(), kept["base"]["release"].as_u64()), (Some("1.2.3"), Some(3)));
    assert!(!text.contains("3141592653") && !text.contains("234567"), "{text}");
    let ScreenRequest::Draft { request, history } = asked else { panic!("{text}") };
    assert_eq!((request.enemies.len(), history.len()), (1, 1));
    assert!(host.ask(&data, nothing, |db| draft_board(db, &request, &history)).is_ok(), "and the app goes on");
}

#[test]
fn a_failed_page_is_kept_with_the_question_of_its_items() {
    let (host, data, folder) = failing("page");
    let asked = || ScreenRequest::Champion(serde_json::from_str(r#"{"championId":"Garen","role":"TOP"}"#).unwrap());
    let me = ItemSeat { champion: Some("Garen".into()), role: Some("TOP".into()), ..ItemSeat::default() };
    let question = ItemQuestion { me, ..ItemQuestion::default() };
    said(host.ask_items(&data, asked, |_| Some(question.clone()), Asker::Page, Progress::Quick, |_, _| fails::<()>()));
    let (text, kept, asked) = only(&folder);
    assert_eq!(serde_json::from_value::<ItemQuestion>(kept["question"].clone()).unwrap(), question);
    assert!(matches!(asked, ScreenRequest::Champion(request) if request.champion_id == "Garen"), "{text}");
}

#[test]
fn a_failed_match_is_kept_without_the_names_of_who_played() {
    let (host, data, folder) = failing("match");
    let request: MatchRequest = serde_json::from_str(
        r#"{"me":{"championId":"Garen","name":"Fulano#BR1","position":"TOP","items":[1001],"level":6,"gold":500},
            "allies":[{"championId":"Garen","name":"Fulano#BR1","items":[]},{"championId":"Ahri","name":"Sicrana#LAN","items":[]}],
            "enemies":[{"championId":"Zed","position":"TOP","items":[],"level":6}],"buildGold":500,"minute":10}"#,
    )
    .unwrap();
    said(host.ask_match(&data, &request, Progress::Quick, |_, _| fails::<()>()));
    let (text, kept, asked) = only(&folder);
    for tells in ["Fulano", "Sicrana", "BR1", "LAN"] {
        assert!(!text.contains(tells), "{text}");
    }
    let question: ItemQuestion = serde_json::from_value(kept["question"].clone()).unwrap();
    assert_eq!((question.minute, question.allies.len()), (10.0, 1), "I am not my own ally");
    let ScreenRequest::Match(again) = asked else { panic!("{text}") };
    assert_eq!((again.minute, again.me.items, again.enemies.len()), (10.0, request.me.items, 1));
    assert_eq!(again.allies.iter().filter(|ally| ally.name == again.me.name).count(), 1);
}
