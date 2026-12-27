//! What a note is made of, in a few words and with the number of each part.

use coach::Lane;
use engine::{ParamValue, Reason};
use gamedata::DamageType;
use serde_json::json;

use super::world::{hand, keys, middle, of, suggest};
use crate::common::strengths::{proven, team};
use crate::common::{missing_in_languages, with_strength};

fn number(reason: &Reason, name: &str) -> Option<ParamValue> {
    reason.params.as_ref().and_then(|params| params.get(name)).cloned()
}

#[test]
fn each_part_is_told_with_the_number_that_went_into_the_note() {
    let table = hand().with("Ahri", Lane::Middle, 1.0, 347.0);
    let db = with_strength(&table.against("Ahri", "Zed", Lane::Middle, proven(282.0)));
    let ahri = of(&suggest(&db, &middle(&[("Zed", Lane::Middle)])), "Ahri");
    assert_eq!(keys(&ahri), ["reason.laneAhead", "reason.goodAgainst", "reason.laterWeaker"]);
    let deltas: Vec<f64> = ahri.reasons.iter().filter_map(|reason| reason.delta).collect();
    assert_eq!((deltas, ahri.score), (vec![3.5, 2.8, -2.5], 3.8));
    assert_eq!(number(&ahri.reasons[0], "gold"), Some(350.0.into()));
    let against = ["champ", "gold"].map(|name| number(&ahri.reasons[1], name));
    assert_eq!(against, [Some("Zed".into()), Some(280.0.into())]);
}

#[test]
fn what_takes_wins_away_is_told_as_such() {
    let table = hand().with("Ahri", Lane::Middle, -0.5, -200.0);
    let db = with_strength(&table.against("Ahri", "Zed", Lane::Middle, proven(-150.0)));
    let ahri = of(&suggest(&db, &middle(&[("Zed", Lane::Middle)])), "Ahri");
    assert_eq!(keys(&ahri), ["reason.laterStronger", "reason.badAgainst", "reason.laneBehind"]);
    assert_eq!(number(&ahri.reasons[2], "gold"), Some(200.0.into()));
}

#[test]
fn a_team_left_with_one_type_of_damage_is_told_only_when_it_would_be_so() {
    let db = with_strength(&hand().one_type(DamageType::Ap, -6.0).one_type(DamageType::Ad, -5.0));
    let with = |allies: &[(&str, Lane)], id: &str| {
        let mut query = middle(&[]);
        query.draft.allies = team(allies);
        of(&suggest(&db, &query), id)
    };
    let mages = [("Teemo", Lane::Top), ("Elise", Lane::Jungle), ("Ziggs", Lane::Bottom)];
    let ahri = with(&mages, "Ahri");
    assert_eq!((keys(&ahri), ahri.score), (vec!["reason.onlyMagic"], -6.0));
    assert!(with(&mages[..2], "Ahri").reasons.is_empty());
    assert!(!keys(&with(&mages, "Zed")).contains(&"reason.onlyMagic"));
    let fighters = [("Darius", Lane::Top), ("Vi", Lane::Jungle), ("Jinx", Lane::Bottom)];
    assert!(keys(&with(&fighters, "Zed")).contains(&"reason.onlyPhysical"));
}

#[test]
fn a_part_too_small_to_choose_by_is_not_told() {
    let db = with_strength(&hand().against("Ahri", "Zed", Lane::Middle, proven(20.0)));
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert_eq!((of(&picks, "Ahri").reasons, of(&picks, "Ahri").score), (Vec::new(), 0.2));
}

#[test]
fn every_reason_has_its_words_in_both_languages() {
    let measured = ["laneAhead", "laneBehind", "laterStronger", "laterWeaker", "goodAgainst", "badAgainst"];
    let others = ["onlyPhysical", "onlyMagic", "fewMatches", "inPool", "mastery"];
    let keys: Vec<String> = measured.iter().chain(&others).map(|key| format!("reason.{key}")).collect();
    assert_eq!(missing_in_languages(&keys), Vec::<String>::new());
    assert_eq!(missing_in_languages(&["counter.history".into()]), Vec::<String>::new());
}

#[test]
fn the_screens_read_the_note_as_it_is_written() {
    let picks = suggest(&with_strength(&hand().with("Ahri", Lane::Middle, -1.0, 0.0)), &middle(&[]));
    let written = json!(of(&picks, "Ahri"));
    let reason = json!({ "delta": -1.0, "key": "reason.laterWeaker" });
    let measured = json!({ "matches": 500, "margin": 0.1 });
    assert_eq!(written, json!({ "id": "Ahri", "score": -1.0, "measured": measured, "reasons": [reason] }));
}
