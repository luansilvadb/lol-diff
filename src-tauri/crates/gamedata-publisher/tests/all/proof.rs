//! The proof of the sheets: what it says of a record, and what it does with one that fails.

use gamedata_publisher::proof::{compare, prove, Code, Compared, Decision, Fate, Finding, Kind};
use serde_json::{json, Value};

use crate::proof_world::{hit, World};

fn sure(findings: Vec<Finding>) -> Vec<(Code, String, String)> {
    findings.into_iter().filter(|f| f.sure).map(|f| (f.code, f.at, f.what)).collect()
}

fn verdict(published: &World, candidate: &World, same: bool) -> Vec<Decision> {
    let (published, candidate) = (published.base(), candidate.base());
    let same = move |_: Kind, _: &str| same;
    let compared = Compared { candidate: &candidate, published: &published, same: &same, identical: &same, same_reading: true };
    compare(&compared)
}

fn only(decisions: Vec<Decision>) -> Decision {
    assert_eq!(decisions.len(), 1, "{decisions:?}");
    decisions.into_iter().next().unwrap()
}

fn has(decision: &Decision, code: Code, at: &str, what: &str) -> bool {
    decision.findings.iter().any(|f| f.code == code && f.at == at && f.what.contains(what))
}

#[test]
fn a_sheet_that_keeps_every_promise_has_nothing_to_tell() {
    let world = World::new();
    let base = world.base();
    assert_eq!(sure(prove(&base, Kind::Champion, "Probe")), []);
    assert_eq!(sure(prove(&base, Kind::Item, "9001")), []);
    assert!(verdict(&world, &World::new(), true).is_empty());
}

#[test]
fn the_heal_the_words_promise_is_missed() {
    let mut world = World::new();
    world.q("probe")["hits"] = json!([hit("Magic")]);
    let found = sure(prove(&world.base(), Kind::Champion, "Probe"));
    assert_eq!(found.len(), 1, "{found:?}");
    let (code, at, what) = &found[0];
    assert_eq!((*code, at.as_str()), (Code::Missing, "Q"));
    assert!(what.starts_with("healing: not in the sheet"), "{what}");
}

#[test]
fn a_promise_only_behind_a_condition_is_uncounted() {
    let mut world = World::new();
    world.q("probe")["controls"][0]["conditional"] = Value::Bool(true);
    let found = sure(prove(&world.base(), Kind::Champion, "Probe"));
    let stun = |(code, at, what): &(Code, String, String)| *code == Code::Uncounted && at == "Q" && what.contains("stun");
    assert!(found.iter().any(stun), "{found:?}");
}

#[test]
fn an_effect_that_stops_counting_keeps_the_published_sheet_where_the_game_did_not_move() {
    let published = World::new();
    let mut candidate = World::new();
    candidate.q("probe")["controls"] = json!([]);
    let decision = only(verdict(&published, &candidate, true));
    assert_eq!((decision.fate, decision.id.as_str()), (Fate::Keep, "Probe"));
    assert!(has(&decision, Code::Lost, "Q", "control Stun"), "{:?}", decision.findings);
    let moved = only(verdict(&published, &candidate, false));
    assert_eq!(moved.fate, Fate::Study);
}

// Changed on purpose and tried by our tests: the published sheet does not come back over it.
#[test]
fn what_our_own_code_changed_goes_out_marked_where_the_game_did_not_move() {
    let published = World::new();
    let mut candidate = World::new();
    candidate.q("probe")["controls"] = json!([]);
    let (published, candidate) = (published.base(), candidate.base());
    let same = |_: Kind, _: &str| true;
    let compared =
        Compared { candidate: &candidate, published: &published, same: &same, identical: &same, same_reading: false };
    let decision = only(compare(&compared));
    assert_eq!(decision.fate, Fate::Study);
    assert!(has(&decision, Code::Lost, "Q", "control Stun"), "{:?}", decision.findings);
}

#[test]
fn a_gap_the_published_sheet_already_had_is_no_news() {
    let mut published = World::new();
    published.q("probe")["hits"] = json!([hit("Magic")]);
    let mut candidate = World::new();
    candidate.q("probe")["hits"] = json!([hit("Magic")]);
    assert!(verdict(&published, &candidate, true).is_empty());
}

#[test]
fn a_gap_still_under_study_stays_told_until_it_is_mended() {
    let mut published = World::new();
    published.q("probe")["hits"] = json!([hit("Magic")]);
    published.kits["probe"]["proof"] = json!({ "gaps": ["missing Q: healing: not in the sheet"], "study": ["Q"] });
    let mut candidate = World::new();
    candidate.q("probe")["hits"] = json!([hit("Magic")]);
    assert_eq!(only(verdict(&published, &candidate, true)).fate, Fate::Study);
    assert!(verdict(&published, &World::new(), false).is_empty());
    // Another gap on a champion already under study: the published sheet is no proven one to keep.
    candidate.kits["probe"]["abilities"][2]["hits"] = json!([]);
    assert_eq!(only(verdict(&published, &candidate, true)).fate, Fate::Study);
}

#[test]
fn a_new_champion_read_without_a_complement_goes_out_under_study() {
    let published = World::new();
    let mut candidate = World::new();
    candidate.add_champion("Fresh");
    candidate.q("fresh")["hits"] = json!([hit("Magic")]);
    let decision = only(verdict(&published, &candidate, false));
    assert_eq!((decision.fate, decision.id.as_str()), (Fate::Study, "Fresh"));
    assert!(has(&decision, Code::Missing, "Q", "healing"), "{:?}", decision.findings);
}

#[test]
fn an_item_whose_field_changed_name_loses_its_effect_and_is_told() {
    let published = World::new();
    let mut candidate = World::new();
    let sheet = &mut candidate.gear["items"][0];
    sheet["pieces"] = json!([]);
    sheet["unresolved"] = json!([{ "what": "Slay", "why": "no data value DamageOnHit" }]);
    let decision = only(verdict(&published, &candidate, true));
    assert_eq!((decision.fate, decision.kind), (Fate::Keep, Kind::Item));
    assert!(has(&decision, Code::Lost, "Slay", "hit Magic"), "{:?}", decision.findings);
    assert!(has(&decision, Code::Unread, "Slay", "no data value DamageOnHit"), "{:?}", decision.findings);
}

#[test]
fn an_effect_the_game_renamed_is_not_lost() {
    let published = World::new();
    let mut candidate = World::new();
    let effects = candidate.english.items.get_mut(&9001).and_then(|item| item.effects.as_mut()).unwrap();
    effects[0].name = "Frenzy".to_string();
    candidate.gear["items"][0]["pieces"][0]["name"] = json!("Frenzy");
    assert!(verdict(&published, &candidate, false).is_empty());
    // Still named by the words, and gone from the sheet: that one is lost.
    let mut dropped = World::new();
    dropped.gear["items"][0]["pieces"] = json!([]);
    assert!(has(&only(verdict(&published, &dropped, false)), Code::Lost, "Slay", "hit Magic"));
}

#[test]
fn an_unchanged_record_with_another_sheet_is_told_only_when_the_reading_is_the_same() {
    let published = World::new();
    let mut candidate = World::new();
    candidate.q("probe")["hits"][0]["formula"] = json!({ "t": [{ "c": [120.0] }] });
    let decision = only(verdict(&published, &candidate, true));
    assert!(has(&decision, Code::Changed, "all", "the sheet did"), "{:?}", decision.findings);
    assert!(verdict(&published, &candidate, false).is_empty());
}
