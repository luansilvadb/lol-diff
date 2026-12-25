//! The combat sheets the database brings for whoever simulates a fight.

use std::collections::HashMap;

use engine::Db;

fn read(files: &[(&str, &str)]) -> Db {
    let files: HashMap<&str, &str> = files.iter().copied().collect();
    Db::read(|file| files.get(file).map(ToString::to_string))
}

const KITS: &str = r#"{"monkeyking":{"champion":"monkeyking","abilities":[],"attack":{"range":175,"ranged":false,
    "windup":0.2,"base_attack_speed":0.7,"attack_speed_ratio":0.7,"attack_speed_per_level":0.03,"missile_speed":null}}}"#;
const GEAR: &str = r#"{"patch":"16.24","items":[],"runes":[],"shards":[],"spells":[]}"#;

#[test]
fn a_champion_s_sheet_is_found_by_its_id_and_the_gear_beside_it() {
    let db = read(&[("kits.json", KITS), ("gear.json", GEAR)]);
    assert_eq!(db.kit("MonkeyKing").map(|kit| kit.champion.as_str()), Some("monkeyking"));
    assert!(db.kit("Ahri").is_none());
    assert_eq!(db.gear().map(|gear| gear.patch.as_str()), Some("16.24"));
}

#[test]
fn a_database_without_sheets_or_with_broken_ones_reads_all_the_same() {
    for files in [&[][..], &[("kits.json", "[1]"), ("gear.json", "{")]] {
        let db = read(files);
        assert!(db.kit("MonkeyKing").is_none() && db.gear().is_none());
        assert!(db.champions().is_empty());
    }
}
