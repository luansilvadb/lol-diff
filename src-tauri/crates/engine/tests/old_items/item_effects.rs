//! The value of item passives for a build class.

use engine::old_items::effect_score;
use engine::ItemStyle;

use crate::common::{db, item};

#[test]
fn effects_count_only_for_the_classes_that_use_them() {
    let db = db();
    let score = |name: &str, style| effect_score(item(&db, name), style);
    assert_eq!(score("Kraken Slayer", ItemStyle::Marksman).1, ["onHitDamage"]);
    assert_eq!(score("Kraken Slayer", ItemStyle::MageBurst).0, 0.0);
    assert!(score("Trinity Force", ItemStyle::Bruiser).1.contains(&"spellblade"));
    assert!(score("Liandry's Torment", ItemStyle::MageBattle).0 > score("Liandry's Torment", ItemStyle::MageBurst).0);
    assert!(score("Rabadon's Deathcap", ItemStyle::MageBurst).1.contains(&"apMultiplier"));
    assert_eq!(score("Infinity Edge", ItemStyle::Marksman).0, 0.0);
}
