//! The rune page, summoner spells and skill order of a build.

use std::collections::{HashMap, HashSet};

use engine::{Build, Db};
use serde_json::json;

use crate::common::{db, setup};

const CASES: [(&str, &str, &str); 6] = [
    ("Jinx", "Caitlyn", "BOTTOM"), ("Darius", "Teemo", "TOP"), ("Syndra", "Zed", "MIDDLE"),
    ("Lulu", "Blitzcrank", "SUPPORT"), ("Vi", "LeeSin", "JUNGLE"), ("Udyr", "LeeSin", "JUNGLE"),
];

fn of(db: &Db, champion: &str, enemy: &str, role: &str) -> Build {
    setup(db, json!({ "championId": champion, "enemyId": enemy, "enemyIds": [enemy], "role": role }))
}

#[test]
fn rune_pages_are_valid_keystone_and_3_primary_2_secondary_from_another_tree_3_shards() {
    let db = db();
    let trees = db.runes().trees.iter();
    let tree_of: HashMap<u32, u32> = trees.flat_map(|t| t.slots.iter().flatten().map(move |r| (r.id, t.id))).collect();
    for (c, e, role) in CASES {
        let runes = of(&db, c, e, role).runes.unwrap();
        let ids = &runes.selected_perk_ids;
        assert_eq!(ids.len(), 9, "{c}");
        assert_ne!(runes.primary_style_id, runes.sub_style_id, "{c}");
        assert!(ids[..4].iter().all(|id| tree_of.get(id) == Some(&runes.primary_style_id)), "{c} primary");
        assert!(ids[4..6].iter().all(|id| tree_of.get(id) == Some(&runes.sub_style_id)), "{c} secondary");
        assert_eq!(ids[..6].iter().collect::<HashSet<_>>().len(), 6, "{c} unique runes");
        assert!(ids[6..].iter().all(|id| db.runes().shards.iter().any(|s| s.id == *id)), "{c} shards");
    }
}

#[test]
fn summoner_spells_follow_the_role() {
    let db = db();
    let spells = |c: &str, e: &str, role: &str| -> Vec<String> {
        let named = |id: &u32| db.summoners().iter().find(|s| s.id == *id).map(|s| s.key.clone()).unwrap();
        of(&db, c, e, role).spells.ids.iter().map(named).collect()
    };
    assert_eq!(spells("Vi", "LeeSin", "JUNGLE"), ["SummonerFlash", "SummonerSmite"]);
    assert!(spells("Jinx", "Caitlyn", "BOTTOM").iter().any(|s| s == "SummonerFlash"));
    assert!(spells("Darius", "Teemo", "TOP").iter().any(|s| s == "SummonerTeleport"));
}

#[test]
fn skill_order_levels_r_at_6_11_16_and_maxes_the_first_ability_first() {
    let db = db();
    let skills = setup(&db, json!({ "championId": "Jinx", "enemyId": "Caitlyn", "role": "BOTTOM" })).skills;
    assert_eq!(skills.max, ["Q", "W", "E"]);
    let levels = skills.levels.unwrap();
    assert_eq!(levels.len(), 18);
    assert_eq!([&levels[5], &levels[10], &levels[15]], ["R", "R", "R"]);
    assert_eq!(levels.iter().filter(|k| *k == "Q").count(), 5);
    let udyr = setup(&db, json!({ "championId": "Udyr", "enemyId": "LeeSin", "role": "JUNGLE" })).skills;
    assert_eq!(udyr.levels, None);
}
