//! The robot's step over the files about to be written: what goes back, what is marked, and that a
//! run that finds nothing new writes the same bytes.

use std::path::PathBuf;

use gamedata_builder::review::{Draft, Evidence};
use gamedata_publisher::proof::{carry, review, Previous, Reviewed};
use gamedata_publisher::validate::Database;
use serde_json::{json, Value};

use crate::proof_world::{hit, World};

pub struct Files {
    pub champions: String,
    pub items: String,
    runes: String,
    kits: Vec<u8>,
    gear: Vec<u8>,
    texts: Vec<(&'static str, String)>,
}

impl Files {
    pub fn of(world: &World) -> Self {
        Self {
            champions: serde_json::to_string(&world.champions).unwrap(),
            items: serde_json::to_string(&world.items).unwrap(),
            runes: serde_json::to_string(&world.runes).unwrap(),
            kits: serde_json::to_vec(&world.kits).unwrap(),
            gear: serde_json::to_vec(&world.gear).unwrap(),
            texts: vec![("en", serde_json::to_string(&world.english).unwrap())],
        }
    }

    /// `bin` stands for the game's file of the champion Probe.
    pub fn review(&mut self, previous: Option<&Previous>, bin: &[u8]) -> Reviewed {
        let mut evidence = Evidence::default();
        evidence.champions.insert("Probe".to_string(), bin);
        let mut draft = Draft {
            champions: &mut self.champions,
            items: &mut self.items,
            runes: &mut self.runes,
            kits: &mut self.kits,
            gear: &mut self.gear,
            texts: &self.texts,
            evidence: &evidence,
        };
        review(previous, &mut draft, true).unwrap()
    }

    /// What a round whose proof did not run does to the files in its place.
    pub fn carry(&mut self, previous: &Previous) {
        let evidence = Evidence::default();
        let mut draft = Draft {
            champions: &mut self.champions,
            items: &mut self.items,
            runes: &mut self.runes,
            kits: &mut self.kits,
            gear: &mut self.gear,
            texts: &self.texts,
            evidence: &evidence,
        };
        carry(previous, &mut draft).unwrap();
    }

    pub fn kits(&self) -> Value {
        serde_json::from_slice(&self.kits).unwrap()
    }
}

pub fn published(name: &str, world: &World, files: &Files) -> (Database, PathBuf) {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("kits.json"), &files.kits).unwrap();
    std::fs::write(folder.join("gear.json"), &files.gear).unwrap();
    let meta = json!({ "version": "1.1.1", "builtAt": "", "champions": 1, "items": 1 });
    let db = Database {
        meta: serde_json::from_value(meta).unwrap(),
        champions: world.champions.clone(),
        items: world.items.clone(),
        runes: world.runes.clone(),
        summoners: Vec::new(),
        texts: vec![("en", world.english.clone())],
        kits: files.kits(),
        gear: serde_json::from_slice(&files.gear).unwrap(),
        typical: Value::Null,
    };
    (db, folder)
}

/// Publishes the world as it is, then reviews `next` against it with the champion's file `bin`.
pub fn after(name: &str, next: &World, bin: &[u8]) -> (Files, Files, Reviewed) {
    let first = World::new();
    let mut old = Files::of(&first);
    old.review(None, b"one");
    let (db, folder) = published(name, &first, &old);
    let mut new = Files::of(next);
    let reviewed = new.review(Some(&Previous { db: &db, folder: &folder }), bin);
    (old, new, reviewed)
}

#[test]
fn the_first_publication_only_remembers() {
    let world = World::new();
    let mut files = Files::of(&world);
    let reviewed = files.review(None, b"one");
    assert!(reviewed.problems.is_empty() && reviewed.kept.is_empty() && reviewed.studied.is_empty());
    let proof = &files.kits()["probe"]["proof"];
    assert_eq!((proof["gaps"].clone(), proof["record"].as_str().unwrap().len()), (json!([]), 16));
    assert_eq!(files.champions, Files::of(&world).champions);
}

#[test]
fn nothing_new_writes_the_same_bytes() {
    let (old, new, reviewed) = after("proof-same", &World::new(), b"one");
    assert!(reviewed.problems.is_empty(), "{reviewed:?}");
    assert_eq!((new.kits, new.gear, new.champions), (old.kits, old.gear, old.champions));
}

#[test]
fn the_published_sheet_comes_back_when_the_game_did_not_move() {
    let mut next = World::new();
    next.q("probe")["hits"] = json!([hit("Magic")]);
    let (old, new, reviewed) = after("proof-keep", &next, b"one");
    assert_eq!(reviewed.kept.len(), 1, "{reviewed:?}");
    assert!(reviewed.kept[0].contains("champion Probe") && reviewed.kept[0].contains("Q:"), "{reviewed:?}");
    assert_eq!(new.kits, old.kits);
    assert!(!new.champions.contains("underStudy"));
}

// A field renamed in the game's files moves their bytes and nothing a player reads.
#[test]
fn a_file_that_moved_without_changing_what_the_champion_does_keeps_the_published_sheet() {
    let mut next = World::new();
    next.q("probe")["hits"] = json!([hit("Magic")]);
    let (old, new, reviewed) = after("proof-renamed", &next, b"two");
    assert_eq!((reviewed.kept.len(), reviewed.studied.len()), (1, 0), "{reviewed:?}");
    assert_eq!(new.kits, old.kits);
}

// A rune sits inside its tree, which has a number too.
#[test]
fn a_rune_under_study_is_marked_where_it_is() {
    let mut first = World::new();
    first.add_rune();
    let mut old = Files::of(&first);
    old.review(None, b"one");
    let (db, folder) = published("proof-rune", &first, &old);
    let mut next = World::new();
    next.add_rune();
    next.gear["runes"][0]["pieces"] = json!([]);
    next.english.runes.get_mut(&8001).unwrap().description = Some("Heals you twice after damage.".to_string());
    let mut new = Files::of(&next);
    let reviewed = new.review(Some(&Previous { db: &db, folder: &folder }), b"one");
    assert_eq!((reviewed.kept.len(), reviewed.studied.len()), (0, 1), "{reviewed:?}");
    let runes: Value = serde_json::from_str(&new.runes).unwrap();
    let rune = &runes["trees"][0]["slots"][0][0];
    assert!(rune["underStudy"].is_array(), "{runes}");
    assert_eq!((rune["id"].clone(), runes["trees"][0]["underStudy"].clone()), (json!(8001), Value::Null));
}

#[test]
fn what_the_reading_newly_gives_up_on_is_noted() {
    let mut next = World::new();
    next.q("probe")["unresolved"] = json!([{ "what": "cooldown", "why": "the game lists none" }]);
    let (_, _, reviewed) = after("proof-unread", &next, b"two");
    assert_eq!(reviewed.unread, ["champion Probe: Q: cooldown: the game lists none"], "{reviewed:?}");
    assert!(reviewed.problems.is_empty(), "a slight doubt is noted and fails nothing: {reviewed:?}");
}

#[test]
fn a_champion_the_game_changed_goes_out_marked() {
    let mut next = World::new();
    next.q("probe")["hits"] = json!([hit("Magic")]);
    next.english.champions.get_mut("Probe").unwrap().spells[0].description.push_str(" Now it also roars.");
    let (_, new, reviewed) = after("proof-study", &next, b"two");
    assert_eq!((reviewed.kept.len(), reviewed.studied.len()), (0, 1), "{reviewed:?}");
    let champions: Value = serde_json::from_str(&new.champions).unwrap();
    assert_eq!(champions[0]["underStudy"], json!(["Q"]));
    assert_eq!(new.kits()["probe"]["proof"]["study"], json!(["Q"]));
    assert_eq!(new.kits()["probe"]["abilities"][1]["hits"].as_array().map(Vec::len), Some(1));
}
