//! Fights read from files and fought again, with made-up ones.

mod common;

use std::path::PathBuf;

use coach::clashes::{bouts, deal, parted, Bout, Fields, Reading, Said, There, Told};
use combat::{Tuning, KNOBS};
use common::{played, world, Draw, World, LANES};
use serde_json::{json, Value};

const MATCHES: u32 = 12;

/// A folder of its own for each test, taken away at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, fights: &[Value]) -> Folder {
        let name = format!("coach-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).expect("a folder");
        // Two files, as they come in several.
        let (one, two) = fights.split_at(fights.len() / 2);
        for (name, some) in [("a.jsonl", one), ("b.jsonl", two)] {
            let lines: Vec<String> = some.iter().map(Value::to_string).collect();
            std::fs::write(path.join(name), lines.join("\n")).expect("a file");
        }
        Folder(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Two against two around the middle, everybody else far away; the second side loses one.
fn fight(world: &World, draw: &mut Draw, game: u32) -> Value {
    let mut players = Vec::new();
    for team in 0..2 {
        for (lane, name) in LANES {
            let there = ["JUNGLE", "MIDDLE"].contains(&name);
            let champion = draw.from(&played(world, name, |_| true)).clone();
            players.push(json!({
                "team": team, "lane": name, "champion": champion, "level": 9, "items": [1001],
                "gold": coach::usual_gold(lane, 12.0), "far": if there { 500.0 } else { 9000.0 },
                "fought": there, "deaths": u32::from(team == 1 && name == "MIDDLE"),
            }));
        }
    }
    json!({"match": game, "tier": "GOLD", "minute": 12.0, "tower": false, "players": players})
}

fn read(world: &World, folder: &Folder, there: There) -> (Vec<Bout>, Told) {
    let reading = Reading {
        folder: &folder.0,
        there,
        takes: &|_| true,
        threads: 2,
    };
    let data = (&world.sheets, &world.typical);
    bouts(data, &reading, &Tuning::default()).expect("the folder reads")
}

#[test]
fn a_fight_is_read_with_who_was_there() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(3);
    let mut one = fight(world, &mut draw, 1);
    // Credited with a part in it, and by the guess too far to have been there.
    one["players"][0]["fought"] = json!(true);
    let folder = Folder::new("there", &[one, fight(world, &mut draw, 2)]);
    let sizes = |there| -> Vec<[usize; 2]> {
        let (bouts, _) = read(world, &folder, there);
        bouts
            .iter()
            .map(|b| b.people.each_ref().map(Vec::len))
            .collect()
    };
    assert_eq!(sizes(There::Fought), [[3, 2], [2, 2]]);
    assert_eq!(sizes(There::Near), [[2, 2], [2, 2]]);
    let (bouts, told) = read(world, &folder, There::Fought);
    assert_eq!((told.read, told.left_out.len()), (2, 0));
    assert!(bouts
        .iter()
        .all(|b| b.won() && b.fell == [0.0, 1.0] && b.margin.is_finite()));
}

#[test]
fn a_fight_is_taken_apart_into_what_it_comes_to_without_each_channel() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(6);
    let all: Vec<Value> = (0..MATCHES).map(|n| fight(world, &mut draw, n)).collect();
    let folder = Folder::new("parted", &all);
    let (whole, _) = read(world, &folder, There::Fought);
    let reading = Reading {
        folder: &folder.0,
        there: There::Fought,
        takes: &|_| true,
        threads: 2,
    };
    let data = (&world.sheets, &world.typical);
    let (apart, _) = parted(data, &reading, &Tuning::default()).expect("the folder reads");
    assert_eq!(apart.len(), whole.len());
    for (one, bout) in apart.iter().zip(&whole) {
        let (margin, falls) = (bout.margin, bout.falls);
        // Two against two: two pairs.
        assert_eq!(one.whole, Said { margin, falls }.deaths() / 2.0);
        assert!(one.parts.iter().any(|part| *part != 0.0));
        assert_ne!(one.core, one.whole);
    }
}

#[test]
fn what_cannot_be_fought_again_is_left_out_and_counted() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(4);
    let mut but = |change: &dyn Fn(&mut Value)| {
        let mut one = fight(world, &mut draw, 1);
        change(&mut one);
        one
    };
    let fights = [
        but(&|_| ()),
        but(&|one| one["tower"] = json!(true)),
        but(&|one| one["players"][2]["deaths"] = json!(1)),
        // Something finished that no sheet describes, and a potion that is no more.
        but(&|one| one["players"][0]["items"] = json!([999_999])),
        but(&|one| one["players"][0]["items"] = json!([2010])),
        but(&|one| one["players"][1]["champion"] = json!("Nobody")),
    ];
    let folder = Folder::new("left", &fights);
    let (bouts, told) = read(world, &folder, There::Fought);
    assert_eq!((told.read, bouts.len()), (6, 2), "{told:?}");
    assert_eq!(told.left_out.values().sum::<usize>(), 4);
    assert_eq!(told.unknown.get(&999_999), Some(&1));
}

#[test]
fn whole_matches_are_dealt_and_always_the_same() {
    let fights: Vec<Value> = (0..40).map(|at| json!({"match": at / 2})).collect();
    let folder = Folder::new("deal", &fights);
    let dealt = |seed| deal(&folder.0, Some(5), seed, 2).expect("the folder reads");
    let [taken, left] = dealt(1);
    assert_eq!((taken.len(), left.len()), (5, 15));
    assert!(taken.is_disjoint(&left));
    assert_eq!(dealt(1), dealt(1));
    assert_ne!(dealt(1), dealt(2));
    let nowhere = deal(&folder.0.join("nothing"), None, 1, 1);
    assert!(nowhere.is_err());
}

#[test]
fn knobs_are_priced_by_match_against_those_of_today() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(6);
    let fights: Vec<Value> = (0..2 * MATCHES)
        .map(|at| fight(world, &mut draw, at % MATCHES))
        .collect();
    let folder = Folder::new("knobs", &fights);
    let reading = Reading {
        folder: &folder.0,
        there: There::Fought,
        takes: &|_| true,
        threads: 2,
    };
    let data = (&world.sheets, &world.typical);
    let (fields, _) = Fields::read(data, &reading).expect("the folder reads");
    assert_eq!((fields.matches(), fields.fights()), (12, 24));
    let mut other = Tuning::default();
    other.set(0, KNOBS[0].most);
    let losses = fields.losses(&[Tuning::default(), other]);
    let [today, other] = losses.try_into().expect("two sets");
    let again = fields.losses(&[Tuning::default()]);
    assert_eq!(today, again[0], "the company changes nothing");
    assert_eq!((today.len(), other.len()), (12, 12));
    assert_ne!(today, other);
}
