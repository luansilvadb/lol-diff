//! What each item is said to be there for.

use engine::plan::{ItemQuestion, Plan, SeenItem};

use crate::common::{id, missing_in_languages};
use crate::world::{db, effort, question};

const KEYS: [&str; 10] = [
    "build.why.against", "build.why.holds", "build.why.lane", "build.why.encounter", "build.why.team", "build.why.effect",
    "build.why.effectNamed", "build.armor", "build.mr", "build.grievous",
];

fn explained(order: &[u32]) -> Plan {
    let db = db();
    let asked = ItemQuestion { minute: 14.0, gold: Some(3000.0), ..question() };
    let mut plan = Plan { order: order.to_vec(), whole: order.to_vec(), settled: true, question: asked, ..Plan::default() };
    plan.question.me.items = Some(vec![SeenItem { id: id(db, "Boots"), since: None }]);
    plan.explained(db, db.book().unwrap(), &effort()).unwrap()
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
