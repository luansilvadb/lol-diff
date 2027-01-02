//! The robot over a small game and a network of canned answers: what goes out, what does not, and what
//! the owner is told.

#[path = "../../engine/tests/common/mod.rs"]
mod small;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use engine::Db;
use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};
use gamedata_publisher::{files_of, judge, rollback, run, Done, Robot, Site};
use serde_json::{json, Map, Value};
use small::{BURNER, FANG, HOURGLASS, PIERCER, USUAL, WOUND};

const LATER: [(u32, f64); 5] = [(WOUND, 20.0), (PIERCER, 15.0), (BURNER, 12.0), (HOURGLASS, 10.0), (FANG, 5.0)];

fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("robot").join(name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// The small game as a database folder, with what `edit` changes in it.
fn database(name: &str, edit: impl FnOnce(&mut HashMap<&'static str, Value>)) -> PathBuf {
    let mut files: HashMap<&str, Value> = small::files(&[(USUAL, 30.0)], &LATER).into_iter().collect();
    let named = |list: &Value, id: &dyn Fn(&Value) -> String, text: Value| -> Map<String, Value> {
        list.as_array().unwrap().iter().map(|one| (id(one), text.clone())).collect()
    };
    let champion = json!({ "name": "N", "title": "", "blurb": "", "allytips": [], "enemytips": [], "passive": { "name": "", "description": "" }, "spells": [] });
    let champions = named(&files["champions.json"], &|one| one["id"].as_str().unwrap().into(), champion);
    let items = named(&files["items.json"], &|one| one["id"].to_string(), json!({ "name": "N", "plaintext": "", "description": "" }));
    let texts = json!({ "champions": champions, "items": items, "runes": {}, "summoners": {} });
    files.extend([("texts/en.json", texts.clone()), ("texts/pt-BR.json", texts)]);
    edit(&mut files);
    let out = folder(name);
    for (file, value) in files {
        gamedata_builder::output::write_file(&out.join(file), value.to_string().as_bytes()).unwrap();
    }
    out
}

fn read(folder: &Path) -> Db {
    Db::read(|file| std::fs::read_to_string(folder.join(file)).ok())
}

#[test]
fn a_whole_database_may_go_out_and_a_broken_one_says_what_is_wrong() {
    assert_eq!(judge(&database("whole", |_| {}), None), [] as [&str; 0]);
    let says = |name: &str, edit: fn(&mut HashMap<&'static str, Value>), what: &str| {
        let problems = judge(&database(name, edit), None);
        assert!(problems.iter().any(|problem| problem.contains(what)), "{what}: {problems:?}");
    };
    says("empty", |files| files.insert("champions.json", json!([])).map_or((), drop), "no champions");
    says("spells", |files| files.get_mut("champions.json").unwrap()[0]["spells"] = json!([]), "without four abilities: 1 (Me)");
    says("name", |files| files.get_mut("texts/pt-BR.json").unwrap()["champions"]["Me"]["name"] = json!(""), "without a name in pt-BR: 1 (Me)");
    says("lanes", |files| files.get_mut("lanes.json").unwrap()["Me"] = json!({}), "Me MIDDLE without items");
    says("number", |files| files.get_mut("items.json").unwrap()[0]["features"]["stats"]["ap"] = json!(-1), "broken number: 1 (Usual)");
}

#[test]
fn what_most_records_lost_or_doubled_is_held_and_what_a_patch_changes_is_not() {
    let published = read(&database("published", |_| {}));
    let against = |name: &str, edit: fn(&mut HashMap<&'static str, Value>)| judge(&database(name, edit), Some(&published));
    assert_eq!(against("patch", |files| files.get_mut("items.json").unwrap()[0]["features"]["stats"]["ap"] = json!(250)), [] as [&str; 0]);
    let all = against("doubled", |files| files.get_mut("champions.json").unwrap().as_array_mut().unwrap().iter_mut().for_each(|one| one["stats"]["hp"] = json!(6000)));
    assert!(all.len() == 1 && all[0].starts_with("champion with a number that jumped: 9"), "{all:?}");
    let gone = against("gone", |files| drop(files.get_mut("champions.json").unwrap().as_array_mut().unwrap().pop()));
    assert_eq!(gone, ["published champion that is gone: 1 (Plain)"]);
}

fn index(site: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(site.join(format!("v{}/index.json", gamedata::SCHEMA))).unwrap()).unwrap()
}

#[test]
fn releases_share_their_files_the_old_ones_go_and_the_one_before_comes_back() {
    let dir = folder("site");
    let site = Site::new(&dir);
    assert!(site.current().unwrap().is_none() && rollback(&site, UNIX_EPOCH).is_err());
    let publish = |text: &str| {
        let from = folder("site-from");
        std::fs::write(from.join("same.json"), "same").unwrap();
        std::fs::write(from.join("new.json"), text).unwrap();
        site.publish("1.1.1", files_of(&from).unwrap(), &from, "now".into()).unwrap()
    };
    assert_eq!((1..=7).map(|n| publish(&n.to_string())).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6, 7]);
    let stored = |kind: &str| std::fs::read_dir(dir.join(format!("v{}/{kind}", gamedata::SCHEMA))).unwrap().count();
    assert_eq!((stored("manifests"), stored("files")), (5, 6), "five releases, and the file they share once");
    assert_eq!(rollback(&site, UNIX_EPOCH).unwrap().release, Some(8));
    assert_eq!(index(&dir)["release"], 8);
    assert_eq!(site.text(&site.current().unwrap().unwrap(), "new.json").as_deref(), Some("6"));
}

/// Nothing but what it is given; empty, it is a network that is down.
#[derive(Default)]
struct Canned(Mutex<HashMap<String, String>>);

impl Source for Canned {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        let answer = self.0.lock().unwrap().get(url).map(|text| text.clone().into_bytes());
        answer.ok_or_else(|| Error::Source { url: url.into(), reason: "offline".into() })
    }
}

#[test]
fn sources_that_are_down_are_told_after_a_day_and_once() {
    let dir = folder("down");
    let source = Canned::default();
    let at = |hours: u64| -> Done {
        let now: SystemTime = UNIX_EPOCH + Duration::from_secs(1_000_000 + hours * 3600);
        let robot = Robot { site: Site::new(dir.join("site")), work: dir.join("work"), source: &source, code: "a".into(), force: false, now, progress: &|_| {} };
        run(&robot).unwrap()
    };
    let told: Vec<bool> = [0, 12, 24, 25].map(|hours| at(hours).problem.is_some()).to_vec();
    assert_eq!(told, [false, false, true, false]);
    assert!(at(26).log.contains("will try again") && at(26).release.is_none());
}
