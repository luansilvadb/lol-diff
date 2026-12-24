//! Champion briefs, and the translations of every team text.

use engine::knowledge::BRIEFS;
use engine::team::text_keys;
use engine::champion_brief;
use gamedata::Champion;
use serde_json::json;

use crate::common::{db, missing_in_languages};
use crate::invented::{catcher, champion};

fn brief(c: &Champion) -> (String, Vec<String>) {
    let brief = champion_brief(Some(c)).expect("a brief");
    (brief.key, brief.traits)
}

#[test]
fn a_brief_names_the_most_specific_class_of_the_champion() {
    assert_eq!(brief(&catcher()).0, "brief.class.CATCHER");
}

#[test]
fn a_brief_lists_at_most_three_standout_traits_most_telling_first() {
    let c = champion("Many", json!({ "archetypes": ["ASSASSIN"],
        "ratings": { "mobility": 3, "damage": 3, "toughness": 1, "difficulty": 3 },
        "traits": { "hardCC": 2, "stealth": 1 } }));
    assert_eq!(brief(&c).1, ["brief.trait.cc", "brief.trait.mobile", "brief.trait.glassCannon"]);
}

#[test]
fn a_champion_without_archetypes_still_gets_a_brief() {
    assert_eq!(brief(&champion("Blank", json!({}))), ("brief.class.OTHER".to_string(), Vec::new()));
}

#[test]
fn a_curated_brief_replaces_the_generated_one() {
    let yuumi = champion("Yuumi", json!({ "archetypes": ["ENCHANTER"], "ratings": { "mobility": 3 } }));
    let curated = BRIEFS.iter().find(|(id, _)| *id == "Yuumi").expect("a curated brief").1;
    assert_eq!(brief(&yuumi), (curated.to_string(), Vec::new()));
}

#[test]
fn an_unknown_champion_has_no_brief() {
    assert_eq!(champion_brief(None), None);
}

#[test]
fn a_ranged_champion_of_a_melee_class_gets_the_ranged_trait() {
    let c = champion("Jayce", json!({ "archetypes": ["FIGHTER"], "attackType": "RANGED" }));
    assert_eq!(brief(&c).1, ["brief.trait.ranged"]);
}

#[test]
fn every_champion_in_the_database_gets_a_brief() {
    assert!(db().champions().iter().all(|c| champion_brief(Some(c)).is_some()));
}

#[test]
fn curated_briefs_use_valid_data_dragon_ids() {
    let db = db();
    let unknown: Vec<&str> = BRIEFS.iter().map(|(id, _)| *id).filter(|id| db.champion(id).is_none()).collect();
    assert_eq!(unknown, Vec::<&str>::new());
}

#[test]
fn every_team_text_exists_in_every_language() {
    let mut keys = text_keys();
    let styles = ["ENGAGE", "PROTECT", "POKE", "PICK", "SPLIT", "MIXED"];
    assert!(styles.iter().all(|s| keys.contains(&format!("comp.plan.{s}.1"))));
    keys.extend(["comp.title", "comp.hint", "comp.warnings", "comp.enemyLabel"].map(String::from));
    keys.extend(styles.iter().flat_map(|s| [format!("comp.style.{s}"), format!("comp.enemy.{s}")]));
    assert_eq!(missing_in_languages(&keys), Vec::<String>::new());
}
