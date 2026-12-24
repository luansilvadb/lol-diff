//! One-on-one matchups, blind-pick safety and what a pick adds to the team.

use std::collections::HashSet;

use engine::counters::{blind_score, counter_list, enemy_team_fit, matchup, pool_bonus, team_needs};
use engine::knowledge::ARCH_BEATS;
use engine::{JsMap, Overrides, Pool};
use gamedata::Champion;
use serde_json::json;

use crate::common::{champ, db, parse};

#[test]
fn a_curated_counter_scores_above_50_with_its_reason() {
    let db = db();
    let m = matchup(champ(&db, "Vayne"), champ(&db, "Darius"), Some("TOP"), Some(&Overrides::default())).unwrap();
    assert!(m.score > 50.0);
    assert!(m.reasons.iter().any(|r| r.key == "reason.knownCounter"));
}

#[test]
fn the_players_overrides_replace_the_curated_counters() {
    let db = db();
    let overrides: Overrides = parse(json!({ "Darius": ["Teemo"] }));
    assert_eq!(counter_list("Darius", Some(&overrides)).unwrap(), [Some("Teemo")]);
    let m = matchup(champ(&db, "Teemo"), champ(&db, "Darius"), Some("TOP"), Some(&overrides)).unwrap();
    assert!(m.reasons.iter().any(|r| r.key == "reason.knownCounter"));
}

#[test]
fn blind_picks_start_at_60_and_every_archetype_in_the_table_is_known() {
    let db = db();
    assert!((blind_score(champ(&db, "Garen"), Some(&Overrides::default())).unwrap().score - 60.0).abs() <= 10.0);
    let known: HashSet<&str> = db.champions().iter().flat_map(|c| &c.archetypes).map(String::as_str).collect();
    let unknown = ARCH_BEATS.iter().map(|(a, _)| *a).filter(|a| !known.contains(a) && *a != "SPECIALIST");
    assert_eq!(unknown.collect::<Vec<_>>(), Vec::<&str>::new());
}

#[test]
fn an_ap_pick_is_wanted_next_to_an_ad_team_the_pool_and_mastery_count() {
    let db = db();
    let allies: Vec<&Champion> = ["Darius", "Zed", "Jinx"].iter().map(|id| champ(&db, id)).collect();
    assert!(team_needs(champ(&db, "Syndra"), &allies).iter().any(|r| r.key == "reason.teamNeedsAP"));
    let fit = enemy_team_fit(champ(&db, "Vayne"), &[champ(&db, "Darius")], Some(&Overrides::default())).unwrap();
    assert!(fit.iter().any(|r| r.key == "reason.goodVsOthers"));
    let ahri = champ(&db, "Ahri");
    let pool: Pool = parse(json!({ "MIDDLE": ["Ahri"] }));
    let mastery: JsMap<Option<f64>> = [(ahri.key.to_string(), Some(120_000.0))].into_iter().collect();
    let bonus = pool_bonus(ahri, Some("MIDDLE"), Some(&pool), Some(&mastery));
    let keys: Vec<&str> = bonus.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["reason.inPool", "reason.mastery"]);
}
