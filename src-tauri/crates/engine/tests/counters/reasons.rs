//! What moved a note, in points and a few words.

use coach::draft::Taken;
use coach::Lane;
use engine::{CounterPick, ParamValue};

use super::world::{hand, keys, middle, suggest, ALIKE};
use crate::common::pairs::Hand;
use crate::common::{missing_in_languages, with_pairs};

fn of(picks: &[CounterPick], id: &str) -> CounterPick {
    picks.iter().find(|pick| pick.id == id).cloned().unwrap_or_else(|| panic!("no {id}"))
}

#[test]
fn each_enemy_and_ally_that_matters_is_named_strongest_first() {
    let table = hand().with("Zed", "MIDDLE", ALIKE).with("Leona", "SUPPORT", ALIKE).with("Jinx", "BOTTOM", ALIKE);
    let table = table.against("Ahri", "Zed", [4.0, 0.0, 0.0]).against("Ahri", "Jinx", [0.0, 0.0, -4.0]);
    let db = with_pairs(&table.beside("Ahri", "Leona", [0.0, 2.0, 0.0]));
    let mut query = middle(&[("Zed", Lane::Middle), ("Jinx", Lane::Bottom)]);
    query.draft.allies = vec![Taken { champion: "Leona".into(), lane: Some(Lane::Support) }];
    let picks = suggest(&db, &query);
    let ahri = of(&picks, "Ahri");
    assert_eq!(keys(&ahri), ["reason.goodAgainst", "reason.goodWith", "reason.badAgainst"]);
    let named = |at: usize| ahri.reasons[at].params.as_ref().and_then(|params| params.get("champ")).cloned();
    assert_eq!([named(0), named(1), named(2)], ["Zed", "Leona", "Jinx"].map(|id| Some(ParamValue::from(id))));
}

#[test]
fn a_strong_or_weak_champion_says_where_it_is_so() {
    let strong = |scenes| {
        let table = Hand::new().with("Ahri", "MIDDLE", ALIKE).with("Syndra", "MIDDLE", ALIKE);
        let db = with_pairs(&table.with("Orianna", "MIDDLE", scenes));
        keys(&of(&suggest(&db, &middle(&[])), "Orianna")).join(" ")
    };
    assert_eq!(strong([3.0, 0.0, 0.5]), "reason.strongLane");
    assert_eq!(strong([0.0, 3.0, 0.5]), "reason.strongSkirmish");
    assert_eq!(strong([0.5, 0.0, 3.0]), "reason.strongTeam");
    assert_eq!(strong([1.0, 0.0, -4.0]), "reason.weakTeam");
}

#[test]
fn a_change_too_small_to_choose_by_is_not_told() {
    let db = with_pairs(&hand().with("Zed", "MIDDLE", ALIKE).against("Ahri", "Zed", [0.3, 0.0, 0.0]));
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert!(picks.iter().all(|pick| pick.reasons.is_empty()), "{picks:?}");
}

#[test]
fn picking_first_warns_of_the_champion_somebody_answers_well() {
    let table = hand().with("Zed", "MIDDLE", ALIKE).with("Fizz", "MIDDLE", ALIKE);
    let db = with_pairs(&table.against("Ahri", "Zed", [-9.0, 0.0, 0.0]).against("Ahri", "Fizz", [9.0, 0.0, 0.0]));
    let first = suggest(&db, &middle(&[]));
    assert_eq!(keys(&of(&first, "Ahri")), ["reason.riskyBlind"]);
    assert_eq!(first.last().unwrap().id, "Ahri");
}

#[test]
fn every_reason_has_its_words_in_both_languages() {
    let scenes = ["Lane", "Skirmish", "Team"].into_iter();
    let scenes = scenes.flat_map(|scene| [format!("strong{scene}"), format!("weak{scene}")]);
    let others = ["goodAgainst", "badAgainst", "goodWith", "badWith", "safeBlind", "riskyBlind", "inPool", "mastery"];
    let keys: Vec<String> = scenes.chain(others.map(String::from)).map(|key| format!("reason.{key}")).collect();
    assert!(missing_in_languages(&keys).is_empty());
}
