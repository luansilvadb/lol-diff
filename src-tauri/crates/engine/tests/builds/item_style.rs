//! The item style of a champion: its class unless its kit says otherwise.

use engine::builds::{class_of, item_style};
use engine::{Db, ItemStyle};

use crate::common::{champ, db, text};

fn style(db: &Db, id: &str) -> String {
    let c = champ(db, id);
    text(item_style(c, class_of(c, Some(&c.positions[0])), None))
}

#[test]
fn most_champions_keep_the_style_of_their_class() {
    let db = db();
    for (id, expected) in [
        ("Jinx", "marksman"), ("Caitlyn", "marksman"), ("Draven", "marksman"), ("Zed", "assassin-ad"),
        ("Darius", "bruiser"), ("Fiora", "bruiser"), ("Syndra", "mage-burst"), ("Azir", "mage-burst"),
        ("Malphite", "tank"), ("Lulu", "enchanter"),
    ] {
        assert_eq!(style(&db, id), expected, "{id}");
    }
    let mut unknown = champ(&db, "MasterYi").clone();
    assert!(unknown.scaling.take().is_some());
    let kept = item_style(&unknown, engine::BuildClass::AssassinAd, None);
    assert_eq!(kept, ItemStyle::AssassinAd);
}

#[test]
fn the_kit_decides_where_the_class_builds_wrongly() {
    let db = db();
    for id in ["MasterYi", "Belveth", "Vayne", "KogMaw", "Kalista"] {
        assert_eq!(style(&db, id), "onhit", "{id}");
    }
    for id in ["Yasuo", "Yone", "Tryndamere"] {
        assert_eq!(style(&db, id), "crit-fighter", "{id}");
    }
    // The game took the critical scaling off Gangplank's passive.
    assert_eq!(style(&db, "Gangplank"), "bruiser");
    for id in ["Kaisa", "Teemo"] {
        assert_eq!(style(&db, id), "ap-attacker", "{id}");
    }
    assert_eq!(style(&db, "Ezreal"), "caster-ad");
    assert_eq!(style(&db, "Akali"), "mage-burst");
}
