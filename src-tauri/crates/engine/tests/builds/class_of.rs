//! Build classes and the champion archetype check they rely on.

use engine::archetypes::has_archetype;
use engine::builds::class_of;
use engine::team::predicates::has;

use crate::common::{champ, db, text};

fn classes(cases: &[(&str, &str, &str)]) {
    let db = db();
    for (id, role, expected) in cases {
        assert_eq!(text(class_of(champ(&db, id), Some(role))), *expected, "{id} {role}");
    }
}

#[test]
fn champions_get_the_build_class_of_their_kit() {
    classes(&[
        ("Jinx", "BOTTOM", "marksman"), ("Lulu", "SUPPORT", "enchanter"), ("Malphite", "TOP", "tank"),
        ("Leona", "SUPPORT", "support-tank"), ("Zed", "MIDDLE", "assassin-ad"), ("Syndra", "MIDDLE", "mage-burst"),
        ("Darius", "TOP", "bruiser"),
    ]);
}

#[test]
fn a_support_mage_in_a_solo_lane_builds_as_a_mage_in_support_as_a_support() {
    classes(&[
        ("Neeko", "TOP", "mage-burst"), ("Neeko", "MIDDLE", "mage-burst"), ("Neeko", "SUPPORT", "mage-burst"),
        ("Leona", "SUPPORT", "support-tank"), ("Seraphine", "BOTTOM", "mage-burst"), ("Karma", "MIDDLE", "mage-burst"),
        ("Rakan", "MIDDLE", "support-tank"),
    ]);
}

#[test]
fn an_archetype_check_is_false_for_a_missing_champion() {
    let db = db();
    assert!(!has(None, &["MARKSMAN"]));
    assert!(has_archetype(champ(&db, "Jinx"), &["MARKSMAN"]));
}
