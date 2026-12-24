//! Fight roles of champions used by the briefs, ally tips and compositions.

use engine::knowledge::{BRIEFS, KEYSTONE_TIPS};
use engine::team::predicates::{class_of_champion, has_cc, is_frontline, is_hyper_carry, is_squishy_carry};

use crate::common::{champ, db};

#[test]
fn fight_roles_follow_archetypes_and_ratings() {
    let db = db();
    assert!(is_hyper_carry(champ(&db, "Jinx")));
    assert!(is_frontline(Some(champ(&db, "Malphite"))));
    assert!(!is_squishy_carry(Some(champ(&db, "Malphite"))));
    assert!(!has_cc(None));
    assert_ne!(class_of_champion(champ(&db, "Lulu")), "OTHER");
}

#[test]
fn the_curated_tables_are_not_empty() {
    assert!(!BRIEFS.is_empty() && !KEYSTONE_TIPS.is_empty());
}
