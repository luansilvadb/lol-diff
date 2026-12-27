//! Magical Footwear in a match: what is asked and told until the free boots come.

use engine::plan::{match_question, ItemQuestion, MatchMemory, Plan};
use engine::screens::MatchRequest;

use crate::common::{id, ids};
use crate::world::{db, effort, playing, FOOTWEAR};

const RUNE_BOOTS: u32 = 2422;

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
