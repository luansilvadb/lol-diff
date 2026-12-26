//! The per-champion knowledge: every entry names a real champion, and is what its builds go by.

use engine::knowledge::CHAMPIONS;
use engine::{BuildClass, ItemStyle};
use serde_json::json;

use crate::common::{db, setup};

#[test]
fn every_entry_is_a_champion() {
    let db = db();
    for (id, _) in CHAMPIONS {
        assert!(db.champion(id).is_some(), "{id}");
    }
}

#[test]
fn builds_follow_the_champion_where_its_class_would_build_it_wrongly() {
    let db = db();
    let of = |id: &str, role: &str| setup(&db, json!({ "championId": id, "role": role }));
    assert_eq!(of("Fizz", "MIDDLE").cls, BuildClass::MageBurst);
    assert_eq!(of("Kayle", "TOP").style, ItemStyle::ApAttacker);
    // It can depend on the role.
    assert_eq!(of("Zilean", "MIDDLE").cls, BuildClass::MageArtillery);
    assert_eq!(of("Zilean", "SUPPORT").cls, BuildClass::Enchanter);
}
