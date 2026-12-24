//! The folder of the patch: it may not be there, not be complete or hold files that do not come or
//! do not read.

mod common;

use std::sync::Mutex;

use gamedata_builder::source::{Source, DDRAGON};
use gamedata_builder::{Error, Result};
use serde_json::json;

use common::*;

struct Logged(FakeSource, Mutex<Vec<String>>);

impl Source for Logged {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.1.lock().unwrap().push(url.to_string());
        self.0.get(url)
    }
}

#[test]
fn a_patch_whose_folder_is_not_there_yet_is_a_source_that_is_down() {
    // Data Dragon is at 15.10; CommunityDragon still only at 15.9.
    let mut source = complete();
    move_data_dragon(&mut source, "15.10.1");
    let logged = Logged(source, Mutex::new(Vec::new()));
    let error = built(&logged, "game-patch").unwrap_err();
    let listing = listing_url("15.10");
    assert!(matches!(&error, Error::Source { url, .. } if *url == listing), "{error}");
    let asked = logged.1.into_inner().unwrap();
    let game: Vec<&String> = asked.iter().filter(|url| url.contains("communitydragon")).collect();
    assert_eq!(game, [&listing], "no other patch's folder, and never `latest`");
}

#[test]
fn a_version_that_names_no_patch_folder_is_refused() {
    let mut source = complete();
    let versions = format!("{DDRAGON}/api/versions.json");
    for bad in ["latest", "15", "../15.9.1", "lolpatch_3.7"] {
        move_data_dragon(&mut source, bad);
        let error = built(&source, "game-version").unwrap_err();
        assert!(matches!(&error, Error::Shape { url, .. } if *url == versions), "{bad}: {error}");
    }
}

#[test]
fn many_champion_files_are_read_each_for_its_champion() {
    let file = |n: u32| {
        let mut file = game_champion();
        file["tacticalInfo"]["difficulty"] = json!(n);
        file.to_string()
    };
    let (champions, _) = built(&many(40, |_| true, file), "game-many").unwrap();
    for champion in champions {
        assert_eq!(champion["ratings"]["difficulty"], champion["key"]);
    }
}

#[test]
fn a_folder_still_being_filled_is_a_source_that_is_down() {
    let good = |_| game_champion().to_string();
    // One in twenty may be missing.
    let (_, warnings) = built(&many(40, |n| n > 2, good), "game-filling-two").unwrap();
    assert_eq!(warnings.iter().filter(|warning| warning.contains("no champion file")).count(), 2);
    let error = built(&many(40, |n| n > 3, good), "game-filling-three").unwrap_err();
    assert!(matches!(&error, Error::Source { url, .. } if *url == listing_url("15.9")), "{error}");
    assert!(error.to_string().contains("3 of 40 champions have no file yet, such as C01"), "{error}");
}

#[test]
fn a_listed_champion_file_that_does_not_come_is_a_source_that_is_down() {
    let mut source = many(40, |_| true, |_| game_champion().to_string());
    source.0.remove(&champion_file_url("15.9", "17"));
    let error = built(&source, "game-file-down").unwrap_err();
    assert!(matches!(&error, Error::Source { url, .. } if *url == champion_file_url("15.9", "17")), "{error}");
}

#[test]
fn a_few_champion_files_in_another_shape_are_left_out_and_many_stop_the_build() {
    let broken = |bad: u32| move |n: u32| if n <= bad { "<html>".to_string() } else { game_champion().to_string() };
    let (champions, warnings) = built(&many(40, |_| true, broken(2)), "game-shape-two").unwrap();
    assert!(warnings.iter().any(|warning| warning.starts_with("CommunityDragon champion files: entry \"C01\" left out: ")));
    // The stand-in: Data Dragon's defence score.
    assert_eq!((&champions[0]["ratings"]["toughness"], &champions[2]["ratings"]["toughness"]), (&json!(2), &json!(1)));
    let error = built(&many(40, |_| true, broken(3)), "game-shape-three").unwrap_err().to_string();
    let folder = champions_folder("15.9");
    let expected = format!("unexpected data in {folder}: 3 of 40 entries do not read, such as \"C01\": ");
    assert!(error.starts_with(&expected), "{error}");
}
