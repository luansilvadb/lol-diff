//! What each item is said to be there for.

use engine::plan::{ItemQuestion, Plan, SeenItem};

use crate::common::{id, missing_in_languages};
use crate::world::{db, effort, question};

const KEYS: [&str; 10] = [
    "build.why.against", "build.why.holds", "build.why.damage", "build.why.health", "build.why.resist", "build.why.haste",
    "build.why.effect", "build.armor", "build.mr", "build.grievous",
];

fn explained(order: &[u32]) -> Plan {
    let db = db();
    let asked = ItemQuestion { minute: 14.0, gold: Some(3000.0), ..question() };
    let mut plan = Plan { order: order.to_vec(), whole: order.to_vec(), settled: true, question: asked, ..Plan::default() };
    plan.question.me.items = Some(vec![SeenItem { id: id(db, "Boots"), since: None }]);
    plan.explained(db, db.book().unwrap(), &effort())
}

#[test]
fn an_item_is_told_by_the_part_that_does_the_work() {
    let db = db();
    let (edge, warmog) = (id(db, "Infinity Edge"), id(db, "Warmog's Armor"));
    let plan = explained(&[edge, warmog]);
    assert!(plan.reasoned);
    let says = |id: u32, key: &str| plan.why.of(id).iter().any(|reason| reason.key == key);
    assert!(says(edge, "build.why.damage"), "{:?}", plan.why);
    assert!(says(warmog, "build.why.health"), "{:?}", plan.why);
    assert!(plan.whole.iter().all(|&id| plan.why.of(id).len() <= 2));
}

#[test]
fn every_reason_has_its_text_in_every_language() {
    assert_eq!(missing_in_languages(&KEYS.map(String::from)), Vec::<String>::new());
}
