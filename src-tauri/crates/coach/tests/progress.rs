//! The readings the app shows: what is kept of a measurement, and that none is ever lost.

use std::path::{Path, PathBuf};
use std::process::Command;

use coach::progress::{add, summed};
use gamedata::{ProgressFile, ProgressReading, Verdict};
use serde_json::{json, Value};

// Made up: what is measured never comes from here.
fn found(at: &str) -> Value {
    json!({
        "at": at, "patch": "9.1", "matches": 5000, "total": { "wins": 0.123_456, "margin": 0.5 },
        "tiers": {
            "high": { "wins": -0.001, "margin": 1.239, "matches": 4000 },
            // So few matches can say anything: this is past what a difference of wins can be.
            "emerald": { "wins": -795.98, "margin": 501.53, "matches": 16 },
        },
        "steps": [{ "match": "5655e235d89e", "item": 3161 }],
        "champions": {
            "Annie": {
                "middle": { "verdict": "passes", "wins": 2.345_67, "margin": 1.0, "matches": 900, "untried": false,
                    "runes_wins": 1.234_56, "runes_margin": 0.5,
                    "items": { "3161": 4 } },
                "support": { "verdict": "measuring", "wins": 1.0, "margin": 9.0, "matches": 120, "untried": false },
                "top": { "verdict": "measuring", "wins": 1.0, "margin": 40.0, "matches": 5, "untried": false },
            },
            "Olaf": { "top": { "verdict": "measuring", "wins": null, "margin": null, "matches": 0, "untried": true } },
        },
    })
}

fn reading(value: Value) -> ProgressReading {
    serde_json::from_value(value).expect("the measurement reads")
}

#[test]
fn only_what_the_app_shows_is_kept_with_two_decimals_at_most() {
    let kept = summed(reading(found("2027-01-10"))).expect("it is sound");
    let expected = json!({
        "at": "2027-01-10", "patch": "9.1", "matches": 5000, "total": { "wins": 0.12, "margin": 0.5 },
        "tiers": { "high": { "wins": 0.0, "margin": 1.24, "matches": 4000 } },
        "champions": {
            "Annie": {
                "middle": { "verdict": "passes", "wins": 2.35, "margin": 1.0, "runes_wins": 1.23, "runes_margin": 0.5, "matches": 900 },
                // 1 in 10 of her matches; the 5 in the top lane are not.
                "support": { "verdict": "measuring", "wins": 1.0, "margin": 9.0, "matches": 120 },
            },
            "Olaf": { "top": { "verdict": "measuring", "matches": 0, "untried": true } },
        },
    });
    let text = serde_json::to_string(&kept).expect("a reading is JSON");
    assert_eq!(text.parse::<Value>().expect("it reads back"), expected);
    assert!(
        !text.contains("-0.0") && !text.contains("5655e235d89e"),
        "{text}"
    );
}

/// The next measurement goes beside the one the code already keeps, and costs nothing of it.
#[test]
fn the_next_reading_leaves_every_champion_of_the_kept_one_as_it_was() {
    let folder = folder("progress-next");
    let (measured, output) = (folder.join("conselho.json"), folder.join("progress.json"));
    let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/progress.json");
    std::fs::copy(&kept, &output).expect("the first reading is kept with the code");
    let readings = |path: &Path| {
        let text = std::fs::read_to_string(path).expect("it is there");
        let file: Value = serde_json::from_str(&text).expect("it reads");
        file["readings"].as_array().expect("readings are a list").clone()
    };
    let before = readings(&output);
    std::fs::write(&measured, found("2099-01-01").to_string()).expect("written");
    assert!(run(&measured, &output));
    let after = readings(&output);
    assert_eq!(after.len(), before.len() + 1);
    let (first, was) = (&after[before.len() - 1], &before[before.len() - 1]);
    assert_eq!(first["at"], was["at"]);
    let champions = was["champions"].as_object().expect("champions are an object");
    assert_eq!(first["champions"].as_object().map(|one| one.len()), Some(champions.len()));
    for (id, lanes) in champions {
        for (role, lane) in lanes.as_object().expect("lanes are an object") {
            let figures = ["verdict", "wins", "margin", "runes_wins", "runes_margin"].map(|key| lane[key].clone());
            assert_eq!(first["champions"][id][role], json!(figures), "{id} {role}");
        }
    }
}

#[test]
fn an_answer_stays_however_seldom_the_lane_is_played() {
    let mut rare = found("2027-01-10");
    rare["champions"]["Annie"]["top"] =
        json!({ "verdict": "loses", "wins": -9.0, "margin": 8.0, "matches": 5 });
    let kept = summed(reading(rare)).expect("it is sound");
    assert_eq!(kept.champions["Annie"]["top"].verdict, Verdict::Loses);
}

#[test]
fn what_makes_no_sense_is_refused_by_name() {
    let refused = |change: &dyn Fn(&mut Value)| {
        let mut value = found("2027-01-10");
        change(&mut value);
        summed(reading(value)).expect_err("it is refused")
    };
    let lane = json!({ "verdict": "measuring", "matches": 1 });
    assert!(refused(&|v| v["champions"]["Olaf"]["TOP"] = lane.clone())
        .contains("Olaf: no lane is called TOP"));
    let bare = json!({ "verdict": "passes", "matches": 9000 });
    let without = refused(&|v| v["champions"]["Olaf"]["top"] = bare.clone());
    assert!(without.contains("Olaf top: a verdict without its number"));
    assert!(refused(&|v| v["at"] = json!("10/01/2027")).contains("10/01/2027"));
}

#[test]
fn a_reading_goes_after_the_older_ones_and_takes_none_out() {
    let mut kept = ProgressFile::default();
    for at in ["2027-02-01", "2027-03-01", "2027-01-01", "2027-02-01"] {
        add(&mut kept, reading(found(at)));
    }
    let days: Vec<&str> = kept.readings.iter().map(|one| one.at.as_str()).collect();
    assert_eq!(
        days,
        ["2027-01-01", "2027-02-01", "2027-02-01", "2027-03-01"]
    );
}

fn run(found: &Path, output: &Path) -> bool {
    let mut command = Command::new(env!("CARGO_BIN_EXE_coach"));
    let told = command.arg("progress").arg(found).arg(output).output();
    told.expect("the command runs").status.success()
}

fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder of its own");
    folder
}

#[test]
fn the_command_adds_a_reading_each_time_and_never_begins_again() {
    let folder = folder("progress-command");
    let (measured, output) = (folder.join("conselho.json"), folder.join("progress.json"));
    let write = |value: Value| std::fs::write(&measured, value.to_string()).expect("written");
    let days = || {
        let text = std::fs::read_to_string(&output).expect("it is there");
        let kept: Value = serde_json::from_str(&text).expect("it reads");
        kept["readings"].as_array().expect("readings are a list").iter()
            .map(|one| one["at"].as_str().expect("a day").to_string()).collect::<Vec<_>>()
    };
    write(found("2027-01-10"));
    assert!(run(&measured, &output));
    write(found("2027-02-10"));
    assert!(run(&measured, &output));
    assert_eq!(days(), ["2027-01-10", "2027-02-10"]);
    // Neither a bad measurement nor a file that does not read costs what was there.
    write(json!({ "at": "2027-03-10" }));
    assert!(!run(&measured, &output));
    assert_eq!(days().len(), 2);
    std::fs::write(&output, "{\"readings\":[").expect("written");
    write(found("2027-03-10"));
    assert!(!run(&measured, &output));
    assert_eq!(
        std::fs::read_to_string(&output).expect("it is there"),
        "{\"readings\":["
    );
}

/// A long history keeps full detail only for the newest measurement.
#[test]
fn twelve_readings_stay_under_160_kibibytes() {
    // Leaves room for multiple lanes per champion in the current 173-champion base.
    const LIMIT: u64 = 160 * 1024;
    let folder = folder("progress-twelve");
    let (measured, output) = (folder.join("conselho.json"), folder.join("progress.json"));
    for day in 1..=12 {
        let mut value = found(&format!("2027-01-{day:02}"));
        let champions = value["champions"].as_object_mut().expect("champions are an object");
        for n in 0..173 {
            champions.insert(format!("Champion{n:03}"), json!({
                "middle": { "verdict": "passes", "wins": 1.23, "margin": 0.5,
                    "runes_wins": 1.1, "runes_margin": 0.7, "matches": 900 }
            }));
        }
        std::fs::write(&measured, value.to_string()).expect("the reading is written");
        assert!(run(&measured, &output));
    }
    let size = std::fs::metadata(&output).expect("the file is there").len();
    println!("12 readings use {size} bytes; limit {LIMIT} bytes");
    assert!(size <= LIMIT, "{size} bytes is above the {LIMIT}-byte limit");
    let saved: Value = serde_json::from_slice(&std::fs::read(&output).expect("the file reads")).expect("the file is JSON");
    let readings = saved["readings"].as_array().expect("readings are a list");
    assert_eq!(readings.len(), 12);
    assert_eq!(readings[0].as_object().expect("summary is an object").len(), 2);
    assert!(readings[0]["champions"]["Champion000"]["middle"].is_array());
    assert!(readings[11]["total"].is_object());
}
