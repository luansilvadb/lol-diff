//! The build of a match: what the champion usually goes for, moved by what the five enemies are.

mod common;

use std::collections::HashMap;

use common::*;
use engine::builds::{plan, Match, Plan, Seat};
use engine::screens::{champion_page, match_screen, AdviceState, ChampionRequest, MatchRequest, StepState};
use engine::EngineError;
use serde_json::{json, Value};

/// The usual item first, three times as bought as the one a test is about.
fn first(other: u32, game: &Match) -> (u32, String) {
    let plan = plan(&db(&[(USUAL, 30.0), (other, 10.0)], &[]), game);
    (plan.order[0].id, plan.order[0].why[0].key.clone())
}

fn ids(plan: &Plan) -> Vec<u32> {
    plan.order.iter().map(|choice| choice.id).collect()
}

const LATER: [(u32, f64); 6] = [(USUAL, 30.0), (WOUND, 20.0), (PIERCER, 15.0), (BURNER, 12.0), (HOURGLASS, 10.0), (VEIL, 9.0)];

#[test]
fn against_nobody_known_it_is_what_the_champion_usually_goes_for() {
    let plan = plan(&db(&[(FANG, 50.0), (USUAL, 40.0)], &LATER), &against(&[]));
    assert_eq!(ids(&plan), [FANG, SWIFT, USUAL, WOUND, PIERCER, BURNER]);
    assert!(plan.order.iter().all(|choice| choice.why[0].key == "why.usual"));
}

#[test]
fn each_rule_brings_its_item_forward_and_says_why() {
    let rules = [
        ("Killer", HOURGLASS, "why.assassins"), ("Plain", MAIL, "why.armor"), ("Witch", CLOAK, "why.resist"),
        ("Healer", WOUND, "why.healers"), ("Giant", PIERCER, "why.resistant"), ("Giant", BURNER, "why.healthy"),
        ("Archer", PLATE, "why.attackers"), ("Warden", BREAKER, "why.shielders"), ("Jailer", VEIL, "why.control"),
    ];
    for (enemy, item, reason) in rules {
        // Five of them are not named one by one.
        let whole = if reason == "why.control" { reason.to_string() } else { format!("{reason}.team") };
        assert_eq!(first(item, &against(&[enemy; 5])), (item, whole), "{enemy}");
    }
    // Direct damage is for whoever is not tough.
    assert_eq!(first(FANG, &against(&["Giant"; 5])).0, USUAL);
}

#[test]
fn a_reason_names_the_champions_it_is_about() {
    let plan = plan(&db(&[(USUAL, 11.0), (WOUND, 10.0)], &[]), &against(&["Healer", "Plain", "Archer"]));
    let why = serde_json::to_value(&plan.order[0].why).unwrap();
    assert_eq!(why, json!([{ "key": "why.healers", "params": { "champs": "Healer" } }]));
}

#[test]
fn healing_is_cut_once() {
    let mut game = against(&["Healer"; 2]);
    assert_eq!(first(WOUND, &game).0, WOUND);
    game.allies = vec![Seat { items: vec![WOUND], ..seat("Archer") }];
    assert_eq!(first(WOUND, &game).0, USUAL);
}

#[test]
fn only_what_an_enemy_finished_changes_the_build() {
    let db = db(&[(USUAL, 30.0), (HOURGLASS, 20.0)], &LATER);
    let with = |items: &[u32]| {
        let mut game = against(&["Witch", "Plain"]);
        game.enemies[1].items = items.to_vec();
        plan(&db, &game)
    };
    assert_eq!(with(&[]), with(&[TOME, BOOTS, 2003]));
    assert_eq!(with(&[STEEL]), with(&[STEEL]), "the same match, the same build");
}

#[test]
fn two_items_the_game_lets_nobody_hold_together_are_never_in_one_build() {
    let order = ids(&plan(&db(&[(USUAL, 30.0)], &[(HOURGLASS, 50.0), (VEIL, 40.0), (WOUND, 5.0), (BURNER, 4.0)]), &against(&[])));
    assert!(order.contains(&HOURGLASS) && !order.contains(&VEIL), "{order:?}");
}

#[test]
fn what_is_held_stays_and_what_is_begun_goes_on() {
    let db = db(&[(USUAL, 30.0), (GROWER, 20.0)], &LATER);
    let mut game = against(&[]);
    // What an item turned into is still that item.
    game.me.items = vec![GROWN, STEEL];
    let bag = plan(&db, &game);
    assert_eq!(bag.held, [GROWER, STEEL]);
    assert!(!ids(&bag).iter().any(|id| [GROWER, STEEL, SWIFT].contains(id)), "{bag:?}");
}

#[test]
fn what_has_to_gather_mana_is_not_begun_late() {
    let place = |share: f64, bag: &[u32]| {
        let later = [(USUAL, 30.0), (WOUND, 20.0), (PIERCER, 15.0), (GROWER, share), (BURNER, 5.0), (FANG, 4.0)];
        let mut game = against(&[]);
        game.me.items = bag.to_vec();
        let plan = plan(&db(&[(USUAL, 30.0)], &later), &game);
        (ids(&plan).iter().filter(|id| **id != SWIFT).position(|id| *id == GROWER), plan.others.iter().any(|one| one.id == GROWER))
    };
    assert_eq!(place(18.0, &[]), (Some(2), false), "third");
    assert_eq!(place(10.0, &[]), (None, true), "it would be the fourth: only a thought for the start");
    assert_eq!(place(10.0, &[USUAL, WOUND, PIERCER]), (None, false));
    assert_eq!(place(10.0, &[USUAL, WOUND, PIERCER, TEAR]), (Some(0), false), "begun in time, it is finished");
}

#[test]
fn free_boots_on_their_way_are_not_what_to_go_for_next() {
    let world = db(&[(USUAL, 30.0)], &LATER);
    let mut game = against(&[]);
    game.me.items = vec![USUAL];
    assert_eq!(ids(&plan(&world, &game))[0], SWIFT);
    game.boots_wait = true;
    assert_eq!(ids(&plan(&world, &game))[1], SWIFT);
}

#[test]
fn boots_answer_the_enemies_too() {
    let boots = |enemies: &[&str]| ids(&plan(&db(&[(USUAL, 30.0)], &LATER), &against(enemies)))[1];
    assert_eq!((boots(&["Witch"; 5]), boots(&["Plain"; 5])), (SWIFT, STEEL));
}

#[test]
fn the_champion_page_has_the_whole_setup_and_says_when_there_is_none() {
    let db = db(&[(USUAL, 30.0)], &LATER);
    let page = |id: &str| {
        let request = ChampionRequest { champion_id: id.into(), role: None, enemy_id: Some("Killer".into()), enemy_ids: Vec::new() };
        champion_page(&db, &request).setup
    };
    let build = page("Me").build.unwrap();
    assert_eq!((build.role.as_deref(), build.enemy_id.as_deref()), (Some("MIDDLE"), Some("Killer")));
    let starters: Vec<(u32, u32)> = build.starters.iter().map(|one| (one.id, one.count)).collect();
    assert_eq!(starters, [(RING, 1), (2003, 2)]);
    let runes = build.runes.unwrap();
    assert_eq!((runes.primary_style_id, runes.sub_style_id, runes.selected_perk_ids.len()), (100, 200, 9));
    assert_eq!((build.skills.max, build.spells.ids), (["Q", "W", "E"].map(String::from).to_vec(), vec![4, 14]));
    assert!(matches!(page("Nobody").build_error, Some(EngineError::UnknownChampion(_))));
}

fn running(items: Value, gold: f64) -> MatchRequest {
    let me = json!({ "championId": "Me", "name": "I", "position": "MIDDLE", "items": items, "level": 6, "gold": gold,
        "abilities": { "Q": 3, "W": 1, "E": 1, "R": 1 } });
    let enemies = json!([{ "championId": "Archer", "position": "BOTTOM", "items": [] }, { "championId": "Killer", "position": "MIDDLE", "items": [] }]);
    serde_json::from_value(json!({ "me": me, "allies": [], "enemies": enemies, "minute": 9 })).unwrap()
}

#[test]
fn a_running_match_says_what_to_buy_with_the_gold_there_is() {
    let db = db(&[(USUAL, 30.0)], &LATER);
    let answer = match_screen(&db, &running(json!([USUAL]), 350.0)).unwrap();
    assert_eq!((answer.opponent, answer.advice.state), (Some(1), AdviceState::Item));
    let main = answer.advice.main.unwrap();
    assert_eq!((main.id, main.missing, main.buy.map(|buy| buy.id)), (SWIFT, 225.0, Some(BOOTS)));
    assert_eq!(answer.steps.iter().map(|step| step.state).take(3).collect::<Vec<_>>(), [StepState::Owned, StepState::Next, StepState::Later]);
    assert_eq!(answer.next_skill.and_then(|next| next.key).as_deref(), Some("Q"));
    assert!(match_screen(&db, &running(json!([3340]), 500.0)).unwrap().starting);
}

#[test]
fn boots_in_the_slot_the_game_does_not_list_are_not_bought_again() {
    let db = db(&[(USUAL, 30.0)], &LATER);
    for boots in [json!({ "id": null, "finished": true }), json!({ "id": STEEL, "finished": true })] {
        let mut request = running(json!([USUAL]), 350.0);
        request.me.hidden_boots = serde_json::from_value(boots).unwrap();
        let answer = match_screen(&db, &request).unwrap();
        assert_eq!(answer.advice.main.map(|main| main.id), Some(HOURGLASS));
        assert!(answer.steps.iter().filter(|step| [SWIFT, STEEL].contains(&step.id)).all(|step| step.state == StepState::Owned));
    }
}

#[test]
fn every_reason_has_its_words_in_both_languages() {
    let rules = ["armor", "resist", "healers", "armored", "resistant", "healthy", "assassins", "attackers", "shielders"];
    let keys = rules.iter().flat_map(|rule| [format!("why.{rule}"), format!("why.{rule}.team")]);
    let keys: Vec<String> = keys.chain(["why.usual", "why.fragile", "why.control"].map(String::from)).collect();
    for lang in ["pt-BR", "en"] {
        let file = format!("{}/../../../src/lang/{lang}.json", env!("CARGO_MANIFEST_DIR"));
        let texts: HashMap<String, Value> = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(keys.iter().find(|key| !texts.contains_key(*key)), None, "{lang}");
    }
}
