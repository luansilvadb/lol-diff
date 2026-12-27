//! Magical Footwear in a match: what is asked and told until the free boots come.

use engine::plan::{match_question, usual, ItemQuestion, MatchMemory, Plan};
use engine::screens::{match_screen, ItemOption, MatchAnswer, MatchRequest, StepState};
use engine::{is_finished_boots, Field};
use serde_json::json;

use crate::common::{id, ids, parse};
use crate::world::{db, effort, playing, FOOTWEAR};

const RUNE_BOOTS: u32 = 2422;
/// Another one of its row.
const OTHER: u32 = 8321;

fn request(minute: f64, items: &[u32], row: u32, takedowns: f64) -> MatchRequest {
    let mut request = playing(minute, 900.0, items);
    request.me.runes = [8010, 9111, 9104, 8299, row, 8345, 5008, 5010, 5001].map(|id| Some(f64::from(id))).to_vec();
    request.me.takedowns = Some(takedowns);
    request
}

fn asked(request: &MatchRequest) -> ItemQuestion {
    let mut memory = MatchMemory::default();
    memory.follow(db(), db().book().unwrap(), request);
    match_question(db(), request, &memory)
}

#[test]
fn takedowns_are_told_only_while_they_bring_boots_sooner() {
    let told = |request: MatchRequest| asked(&request).me.takedowns;
    assert_eq!(told(request(6.0, &[], FOOTWEAR, 3.0)), Some(3));
    assert_eq!(told(request(6.0, &[RUNE_BOOTS], FOOTWEAR, 8.0)), None, "they came");
    assert_eq!(told(request(6.0, &[], 8321, 3.0)), None, "another rune");
    assert_eq!(told(request(14.0, &[], FOOTWEAR, 3.0)), None, "they were due long ago");
}

#[test]
fn a_recommendation_that_is_carried_on_does_not_go_for_boots_before_they_are_sold() {
    let db = db();
    let all = ids(db, &["Trinity Force", "Plated Steelcaps", "Black Cleaver"]);
    let plan = Plan { order: all.clone(), whole: all.clone(), settled: true, ..Plan::default() };
    let carried = |row: u32, takedowns: f64| plan.carried(db, &asked(&request(9.0, &all[..1], row, takedowns))).order;
    assert_eq!(carried(FOOTWEAR, 0.0), [all[2], all[1]]);
    assert_eq!(carried(FOOTWEAR, 5.0), [all[1], all[2]], "they came at 8:15");
    assert_eq!(carried(8321, 0.0), [all[1], all[2]], "another rune");
}

#[test]
fn a_match_with_the_rune_is_told_to_buy_no_boots_until_they_come() {
    let (db, basic) = (db(), id(db(), "Boots"));
    let boots = |id: &u32| *id == basic || db.item(*id).is_some_and(|item| item.category == "boots");
    for minute in [2.0, 5.0, 9.0] {
        let plan = Plan::advise(db, db.book().unwrap(), &asked(&request(minute, &[], FOOTWEAR, 1.0)), &effort());
        assert!(plan.settled && !plan.order.first().is_some_and(boots), "{minute}: {:?}", plan.order);
        assert!(!plan.buy.unwrap().iter().any(boots), "{minute}");
    }
}

fn is_boots(id: u32) -> bool {
    id == crate::common::id(db(), "Boots") || is_finished_boots(db(), f64::from(id))
}

/// The screen over what is usual, which goes for the boots second.
fn screen(gold: f64, request: MatchRequest) -> MatchAnswer {
    let mut request = request;
    (request.me.gold, request.build_gold) = (gold, gold);
    let plan = usual(db(), db().book().unwrap(), &asked(&request));
    match_screen(db(), &request, &plan).unwrap()
}

/// The boots offered as something to buy now, wherever, each with what is left to pay.
fn offered(answer: &MatchAnswer) -> Vec<(u32, f64)> {
    let advice = &answer.advice;
    let options = advice.main.iter().chain(&advice.others).chain(&answer.situational);
    let boots = |option: &&ItemOption| is_boots(option.id) || option.buy.as_ref().is_some_and(|buy| is_boots(buy.id));
    options.filter(boots).map(|option| (option.id, option.cost)).collect()
}

fn state(answer: &MatchAnswer) -> Option<StepState> {
    answer.steps.iter().find(|step| is_boots(step.id)).map(|step| step.state)
}

#[test]
fn boots_are_offered_nowhere_before_the_free_ones_come_and_leave_no_gap() {
    let sword = id(db(), "Long Sword");
    // Enough for the finished pair, for the plain one alone, and for neither.
    for (minute, gold) in [(7.0, 1300.0), (5.0, 400.0), (11.9, 100.0)] {
        for items in [vec![], vec![sword]] {
            let with = screen(gold, request(minute, &items, FOOTWEAR, 0.0));
            let without = screen(gold, request(minute, &items, OTHER, 0.0));
            assert_eq!(offered(&with), [], "{minute} {items:?}");
            assert_eq!(offered(&without).len(), 1, "{minute} {items:?}");
            assert_eq!(with.advice.others.len(), without.advice.others.len());
            assert_eq!(with.situational.len(), without.situational.len());
            // The plan still has them in their place, and says that they are not to be had.
            assert_eq!((state(&with), state(&without)), (Some(StepState::Waiting), Some(StepState::Later)));
            assert_eq!(with.full_ids, without.full_ids);
        }
    }
}

#[test]
fn the_finished_pair_is_offered_for_the_difference_once_the_free_one_is_there() {
    let steelcaps = id(db(), "Plated Steelcaps");
    let full = offered(&screen(1300.0, request(7.0, &[], OTHER, 0.0)))[0].1;
    // By itself, and brought sooner by takedowns.
    for (minute, takedowns) in [(12.0, 0.0), (8.25, 5.0)] {
        let answer = screen(1300.0, request(minute, &[RUNE_BOOTS], FOOTWEAR, takedowns));
        assert_eq!(offered(&answer), [(steelcaps, full - 300.0)], "{minute}");
        assert_eq!(state(&answer), Some(StepState::Later));
    }
}

#[test]
fn a_recommendation_of_before_the_match_does_not_bring_boots_back() {
    let db = db();
    let (basic, sheen, force) = (id(db, "Boots"), id(db, "Sheen"), id(db, "Trinity Force"));
    let order = vec![id(db, "Plated Steelcaps"), force];
    let plan = Plan { whole: order.clone(), order, buy: Some(vec![basic, sheen]), settled: true, ..Plan::default() };
    let next = |row: u32| match match_screen(db, &request(5.0, &[], row, 0.0), &plan).unwrap().build.next {
        Field::Value(next) => (next.id, next.buy.map(|buy| buy.id)),
        _ => panic!("nothing next"),
    };
    assert_eq!(next(FOOTWEAR), (force, Some(sheen)));
    assert_eq!(next(OTHER), (plan.order[0], Some(basic)));
}

#[test]
fn the_gold_made_is_the_same_on_both_sides_of_the_twelfth_minute() {
    let earned = |minute: f64, items: &[u32], row: u32| {
        let plan = Plan::advise(db(), db().book().unwrap(), &asked(&request(minute, items, row, 5.0)), &effort());
        plan.previous.expect("worked out").earned
    };
    for minute in [8.6, 11.95, 12.05] {
        assert_eq!(earned(minute, &[RUNE_BOOTS], FOOTWEAR), 900.0, "{minute}");
    }
    // Bought by whoever has another rune.
    assert_eq!(earned(8.6, &[id(db(), "Boots")], OTHER), 1200.0);
}

#[test]
fn the_free_boots_are_no_purchase() {
    let (basic, sword) = (id(db(), "Boots"), id(db(), "Long Sword"));
    let then = |now: MatchRequest| {
        let mut memory = MatchMemory::default();
        memory.follow(db(), db().book().unwrap(), &request(8.0, &[], FOOTWEAR, 5.0));
        memory.follow(db(), db().book().unwrap(), &now);
        let asked = match_question(db(), &now, &memory);
        (asked.last_purchase, asked.in_base)
    };
    assert_eq!(then(request(8.25, &[RUNE_BOOTS], FOOTWEAR, 5.0)), (None, false));
    let mut unlisted = request(8.25, &[], FOOTWEAR, 5.0);
    unlisted.me.hidden_boots = Some(parse(json!({ "id": RUNE_BOOTS, "finished": false })));
    assert_eq!(then(unlisted), (None, false));
    let bought = (Some(8.25), true);
    assert_eq!(then(request(8.25, &[RUNE_BOOTS, sword], FOOTWEAR, 5.0)), bought, "something else was");
    assert_eq!(then(request(8.25, &[basic], OTHER, 5.0)), bought, "plain boots of the shop");
}
