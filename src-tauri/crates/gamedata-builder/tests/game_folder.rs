//! The folder of the patch: it may not be there, not be complete or hold files that do not come or
//! do not read.

mod common;

use gamedata_builder::Error;
use serde_json::json;

use common::*;

#[test]
fn a_patch_whose_folder_is_not_there_yet_is_a_source_that_is_down() {
    // `latest` is at 15.10, whose lists cannot be had yet.
    let mut source = complete();
    source.0.insert(latest_url(), latest("15.10"));
    let error = built(&source, "game-patch").unwrap_err();
    // The first of the lists: no other patch's folder is read instead.
    assert!(matches!(&error, Error::Source { url, .. } if *url == watched("15.10")[0]), "{error}");
}

#[test]
fn the_next_patch_is_read_from_its_own_folder() {
    let mut source = complete();
    move_patch(&mut source, "15.10");
    source.0.retain(|url, _| !url.contains("/15.9/"));
    built(&source, "game-next-patch").unwrap();
}

#[test]
fn a_version_that_names_no_patch_folder_is_refused() {
    let mut source = complete();
    for bad in ["latest", "15", "../15.9", "lolpatch_3.7"] {
        source.0.insert(latest_url(), json!({ "version": bad }).to_string());
        let error = built(&source, "game-version").unwrap_err();
        assert!(matches!(&error, Error::Shape { url, .. } if *url == latest_url()), "{bad}: {error}");
    }
}

fn ahri(_: u32) -> String {
    champion().to_string()
}

#[test]
fn many_champion_files_are_read_each_for_its_champion() {
    let file = |n: u32| {
        let mut file = champion();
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
    // One in twenty may be missing.
    let (champions, warnings) = built(&many(40, |n| n > 2, ahri), "game-filling-two").unwrap();
    assert_eq!(champions.len(), 38);
    assert_eq!(warnings.iter().filter(|warning| warning.contains("no champion file")).count(), 2);
    let error = built(&many(40, |n| n > 3, ahri), "game-filling-three").unwrap_err();
    assert!(matches!(&error, Error::Source { url, .. } if *url == listing_url("15.9")), "{error}");
    assert!(error.to_string().contains("3 of 40 champions have no file yet, such as C01"), "{error}");
}

#[test]
fn a_listed_champion_file_that_does_not_come_is_a_source_that_is_down() {
    let mut source = many(40, |_| true, ahri);
    source.0.remove(&champion_file_url("15.9", "17"));
    let error = built(&source, "game-file-down").unwrap_err();
    assert!(matches!(&error, Error::Source { url, .. } if *url == champion_file_url("15.9", "17")), "{error}");
}

#[test]
fn a_few_champion_files_in_another_shape_are_left_out_and_many_stop_the_build() {
    let broken = |bad: u32| move |n: u32| if n <= bad { "<html>".to_string() } else { ahri(n) };
    let (champions, warnings) = built(&many(40, |_| true, broken(2)), "game-shape-two").unwrap();
    assert_eq!(champions.len(), 38);
    assert!(warnings.iter().any(|warning| warning.starts_with("CommunityDragon champions: entry \"C01\" left out: ")));
    let error = built(&many(40, |_| true, broken(3)), "game-shape-three").unwrap_err().to_string();
    let folder = champions_folder("15.9");
    let expected = format!("unexpected data in {folder}: 3 of 40 entries do not read, such as \"C01\": ");
    assert!(error.starts_with(&expected), "{error}");
}

// The records of the first `bad` champions say nothing about armor per level.
fn without_armor(bad: u32) -> FakeSource {
    let mut source = many(40, |_| true, ahri);
    for n in 1..=bad {
        let mut file = record_file(&format!("C{n:02}"));
        file[format!("Characters/C{n:02}/CharacterRecords/Root")]["armorPerLevelModifiable"] = json!(null);
        let edited = file.to_string().replace("\"armorPerLevelModifiable\":null", "\"gone\":1");
        source.0.insert(record_url("15.9", &format!("c{n:02}")), edited);
    }
    source
}

#[test]
fn a_field_missing_from_many_records_is_not_read_as_zero() {
    let (champions, _) = built(&without_armor(10), "game-absent-few").unwrap();
    assert_eq!(champions[0]["stats"]["armorperlevel"], 0);
    let error = built(&without_armor(11), "game-absent-many").unwrap_err();
    assert!(matches!(&error, Error::Shape { .. }), "{error}");
    let expected = "the records of 11 of 40 champions have no value of armorperlevel";
    assert!(error.to_string().contains(expected), "{error}");
}

#[test]
fn a_record_without_a_field_every_champion_has_names_it() {
    let mut source = network();
    let edited = source.0[&record_url("15.9", "ahri")].replace("baseHPModifiable", "gone");
    source.0.insert(record_url("15.9", "ahri"), edited);
    let error = built(&source, "game-absent-required").unwrap_err().to_string();
    assert!(error.contains("the record has no field baseHPModifiable"), "{error}");
}
