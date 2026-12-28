//! What each item is said to be there for.

use engine::plan::{ItemQuestion, Plan, SeenItem};

use crate::common::{id, missing_in_languages};
use crate::world::{db, effort, question};

const SWAPPED: &str = "build.why.swapped";

const KEYS: [&str; 11] = [
    SWAPPED, "build.why.against", "build.why.holds", "build.why.lane", "build.why.encounter", "build.why.team", "build.why.effect",
    "build.why.effectNamed", "build.armor", "build.mr", "build.grievous",
];

fn planned(order: &[u32]) -> Plan {
    let asked = ItemQuestion { minute: 14.0, gold: Some(3000.0), ..question() };
    let mut plan = Plan { order: order.to_vec(), whole: order.to_vec(), settled: true, question: asked, ..Plan::default() };
    plan.question.me.items = Some(vec![SeenItem { id: id(db(), "Boots"), since: None }]);
    plan
}

fn told(plan: Plan) -> Plan {
    plan.explained(db(), db().book().unwrap(), &effort()).unwrap()
}

fn explained(order: &[u32]) -> Plan {
    told(planned(order))
}

#[test]
fn every_item_has_its_numbers_and_no_more_than_two_reasons() {
    let db = db();
    let order = [id(db, "Infinity Edge"), id(db, "Warmog's Armor")];
    let plan = explained(&order);
    assert!(plan.reasoned);
    let numbers = plan.why.numbers(&order);
    assert_eq!(numbers.iter().map(|why| why.item).collect::<Vec<_>>(), order);
    assert!(numbers.iter().all(|why| why.gain > 0.0 && !why.enemies.is_empty()), "{numbers:?}");
    for id in order {
        let reasons = plan.why.of(id);
        assert!(reasons.len() <= 2 && reasons.iter().all(|reason| KEYS.contains(&reason.key.as_str())), "{reasons:?}");
    }
}

// The kind of fight is named of the item that leans to it, which is told by the others.
#[test]
fn an_item_alone_is_not_said_to_be_for_a_kind_of_fight() {
    let db = db();
    let edge = id(db, "Infinity Edge");
    let plan = explained(&[edge]);
    let scenes = ["build.why.lane", "build.why.encounter", "build.why.team"];
    assert!(!plan.why.of(edge).iter().any(|reason| scenes.contains(&reason.key.as_str())), "{:?}", plan.why);
}

#[test]
fn every_reason_has_its_text_in_every_language() {
    assert_eq!(missing_in_languages(&KEYS.map(String::from)), Vec::<String>::new());
}

#[test]
fn a_swap_is_said_of_boots_the_match_does_not_get_to() {
    let names = ["Trinity Force", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Eclipse", "Berserker's Greaves"];
    let order = names.map(|name| id(db(), name));
    let boots = order[5];
    let plan = told(Plan { swapped: Some(boots), ..planned(&order) });
    let said: Vec<&str> = plan.why.of(boots).iter().map(|reason| reason.key.as_str()).collect();
    assert_eq!(said, [SWAPPED]);
    let numbers = plan.why.numbers(&[boots]);
    assert!(numbers.len() == 1 && numbers[0].long && numbers[0].gain == 0.0, "{numbers:?}");
}

#[test]
fn a_swap_takes_the_place_of_one_of_the_two_reasons() {
    // One with two reasons of its own.
    let order = ["Randuin's Omen", "Warmog's Armor"].map(|name| id(db(), name));
    let before = explained(&order);
    let plan = told(Plan { swapped: Some(order[0]), ..planned(&order) });
    let (was, said) = (before.why.of(order[0]), plan.why.of(order[0]));
    assert_eq!((was.len(), said.len()), (2, 2), "{said:?} {was:?}");
    assert_eq!((said[0].key.as_str(), &said[1]), (SWAPPED, &was[0]));
}

#[test]
fn what_is_only_named_beside_the_order_has_its_reasons_and_no_replacement() {
    let order = [id(db(), "Infinity Edge")];
    let beside = id(db(), "Warmog's Armor");
    let plan = told(Plan { others: vec![vec![beside]], ..planned(&order) });
    assert!(!plan.why.of(beside).is_empty());
    let numbers = plan.why.numbers(&[beside]);
    assert!(numbers.len() == 1 && numbers[0].gain > 0.0 && numbers[0].second.is_none(), "{numbers:?}");
}
