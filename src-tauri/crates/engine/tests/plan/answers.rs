//! What is usual, the last recommendation brought up to date and one worked out.

use engine::plan::{usual, ItemQuestion, Plan, SeenItem};

use crate::common::{id, ids};
use crate::world::{db, effort, question};

fn holding(items: &[u32]) -> ItemQuestion {
    let mut asked = question();
    asked.minute = 14.0;
    asked.gold = Some(700.0);
    asked.me.items = Some(items.iter().map(|&id| SeenItem { id, since: None }).collect());
    asked
}

fn advised(asked: &ItemQuestion) -> Plan {
    Plan::advise(db(), db().book().unwrap(), asked, &effort())
}

#[test]
fn what_is_usual_leaves_out_what_is_held() {
    let db = db();
    let plan = |items: &[u32]| usual(db, db.book().unwrap(), &holding(items));
    let all = ids(db, &["Trinity Force", "Plated Steelcaps", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Eclipse"]);
    assert_eq!((plan(&[]).order, plan(&[]).settled), (all.clone(), false));
    // Another pair of boots ends the boots, and an item outside the build takes a place.
    let (greaves, gage, hydra) = (id(db, "Berserker's Greaves"), id(db, "Sterak's Gage"), id(db, "Titanic Hydra"));
    let held = plan(&[greaves, gage, hydra]);
    assert_eq!(held.order, [all[0], all[2], all[4]]);
    assert_eq!(held.whole, [greaves, gage, hydra, all[0], all[2], all[4]]);
}

#[test]
fn a_champion_nobody_describes_gets_an_answer_with_nothing_to_wait_for() {
    let mut asked = question();
    asked.me.champion = Some("Nobody".into());
    let plan = advised(&asked);
    assert!(plan.settled && plan.reasoned && plan.whole.is_empty());
}

#[test]
fn the_same_question_saved_and_asked_again_gets_the_same_answer() {
    let mut asked = holding(&[id(db(), "Phage")]);
    let first = advised(&asked);
    assert!(first.settled && !first.order.is_empty() && first.refused == 0);
    asked.previous = first.previous.clone();
    asked.minute = 14.6;
    let next = advised(&asked);
    assert_eq!(next.order, first.order, "nothing happened");
    let saved = serde_json::to_string(&asked).unwrap();
    let read: ItemQuestion = serde_json::from_str(&saved).unwrap();
    assert_eq!(read, asked);
    assert_eq!(advised(&read), next);
}

#[test]
fn at_the_start_the_first_item_is_told_apart_from_the_order() {
    let mut asked = question();
    asked.gold = Some(500.0);
    let plan = advised(&asked);
    let start = plan.start.expect("a starting item");
    assert_eq!(db().item(start).map(|item| item.category.as_str()), Some("starter"));
    assert!(!plan.order.contains(&start) && plan.buy.is_some_and(|buy| !buy.contains(&start)));
}

#[test]
fn a_recommendation_holds_for_a_little_time_and_gold_and_for_older_questions() {
    let asked = holding(&[]);
    let plan = Plan { settled: true, question: asked.clone(), ..Plan::default() };
    let at = |minute: f64, gold: f64| ItemQuestion { minute, gold: Some(gold), ..asked.clone() };
    assert!(plan.answers(&at(14.5, 740.0)) && plan.answers(&at(13.0, 100.0)));
    assert!(!plan.answers(&at(14.5, 800.0)) && !plan.answers(&at(15.5, 740.0)));
    assert!(!plan.answers(&holding(&[id(db(), "Phage")])), "something was bought");
    assert!(!Plan { settled: false, ..plan.clone() }.answers(&asked));
}

#[test]
fn a_carried_recommendation_drops_what_was_bought_and_its_purchase_with_it() {
    let db = db();
    let order = ids(db, &["Trinity Force", "Plated Steelcaps", "Black Cleaver"]);
    let sheen = id(db, "Sheen");
    let plan = Plan { order: order.clone(), whole: order.clone(), buy: Some(vec![sheen]), settled: true, question: holding(&[]), ..Plan::default() };
    let same = plan.carried(db, &ItemQuestion { gold: Some(760.0), ..holding(&[]) });
    assert_eq!((same.buy.as_deref(), same.settled), (Some(&[sheen][..]), false));
    let next = plan.carried(db, &holding(&[order[0]]));
    assert_eq!((next.order, next.whole, next.buy), (order[1..].to_vec(), order.clone(), None));
    // What was on the list leaves it, and the rest of the list stays.
    let phage = id(db, "Phage");
    let two = Plan { buy: Some(vec![sheen, phage]), ..plan };
    assert_eq!(two.carried(db, &ItemQuestion { gold: Some(100.0), ..holding(&[sheen]) }).buy, Some(vec![phage]));
}
