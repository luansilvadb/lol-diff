//! The per-champion knowledge: every entry names a real champion, a valid max order and a
//! keystone whose whole page exists in the current rune trees.

use engine::builds::class_of;
use engine::knowledge::{known_keystone, ByRole, CHAMPIONS};
use engine::loadout::role_preset;
use engine::{Build, Db};
use serde_json::json;

use crate::common::{build, db, name};

fn rune_names<'a>(db: &'a Db, tree: &str) -> Vec<&'a str> {
    let found = db.runes().trees.iter().find(|t| t.name_en == tree);
    found.map(|t| t.slots.iter().flatten().map(|r| r.name_en.as_str()).collect()).unwrap_or_default()
}

fn keystone<'a>(db: &'a Db, build: &Build) -> Option<&'a str> {
    let first = *build.runes.as_ref()?.selected_perk_ids.first()?;
    let row = db.runes().trees.iter().filter_map(|t| t.slots.first()).flatten();
    row.into_iter().find(|r| r.id == first).map(|r| r.name_en.as_str())
}

#[test]
fn every_entry_is_a_champion_with_a_valid_max_order() {
    let db = db();
    for (id, known) in CHAMPIONS {
        assert!(db.champion(id).is_some(), "{id}");
        let orders: Vec<&str> = match &known.max {
            Some(ByRole::All(order)) => vec![order],
            Some(ByRole::Per(map)) => map.iter().map(|(_, order)| *order).collect(),
            None => Vec::new(),
        };
        for order in orders {
            let mut abilities: Vec<char> = order.chars().collect();
            abilities.sort_unstable();
            assert_eq!(abilities, ['E', 'Q', 'W'], "{id}");
        }
    }
}

#[test]
fn every_champion_in_every_role_it_is_played_gets_a_rune_page_that_exists() {
    let db = db();
    for c in db.champions() {
        for role in &c.positions {
            let p = role_preset(class_of(c, Some(role)), Some(role), Some(c));
            let main = rune_names(&db, p.tree);
            let sub = rune_names(&db, p.sub);
            for rune in [p.keystone].iter().chain(&p.rows) {
                assert!(main.contains(rune), "{} {role}: {rune} not in {}", c.id, p.tree);
            }
            for rune in &p.sub_runes {
                assert!(sub.contains(rune), "{} {role}: {rune} not in {}", c.id, p.sub);
            }
            if let Some(own) = known_keystone(&c.id, Some(role)) {
                assert_eq!(p.keystone, own, "{} {role}", c.id);
            }
        }
    }
}

#[test]
fn builds_follow_the_champion_where_its_class_would_build_it_wrongly() {
    let db = db();
    let of = |id: &str, role: &str| build(&db, json!({ "championId": id, "role": role }));
    let fizz = of("Fizz", "MIDDLE");
    assert_eq!(fizz.cls, engine::BuildClass::MageBurst);
    assert_eq!(keystone(&db, &fizz), Some("Electrocute"));
    let zyra = of("Zyra", "SUPPORT");
    let names: Vec<&str> = zyra.full.iter().map(|&i| name(&db, i)).collect();
    let tanky = ["Sunfire Aegis", "Warmog's Armor", "Unending Despair"];
    assert!(!names.iter().any(|n| tanky.contains(n)), "{names:?}");
    assert_eq!(keystone(&db, &of("Jhin", "BOTTOM")), Some("Fleet Footwork"));
    assert_eq!(of("Viktor", "MIDDLE").skills.max, ["Q", "E", "W"]);
    // The max order can depend on the role: AD Shaco in the jungle, AP Shaco in support.
    assert_eq!(of("Shaco", "JUNGLE").skills.max, ["E", "Q", "W"]);
    assert_eq!(of("Shaco", "SUPPORT").skills.max, ["W", "E", "Q"]);
}
