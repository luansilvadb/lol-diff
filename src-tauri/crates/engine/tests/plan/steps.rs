//! A recommendation called off, or given up on, between two steps.

use engine::plan::{unweighed, usual, Effort, Plan, Stop};
use engine::screens::Progress;

use crate::world::{db, effort, question};

#[test]
fn what_was_called_off_is_no_answer() {
    let stop = Stop::default();
    stop.pull();
    let effort = Effort { stop, ..effort() };
    let book = db().book().unwrap();
    let begun = usual(db(), book, &question());
    let steps = [begun.clone(), Plan { equipped: true, ..begun.clone() }, Plan { equipped: true, settled: true, ..begun }];
    assert!(steps.into_iter().all(|plan| plan.further(db(), book, &effort).is_none()));
}

#[test]
fn what_failed_keeps_what_there_was_and_waits_for_nothing() {
    let begun = usual(db(), db().book().unwrap(), &question());
    let failed = begun.clone().failed();
    assert_eq!(Progress::of(Some(&failed)), Progress::Whole);
    assert_eq!((failed.order, failed.perks, failed.skills), (begun.order, begun.perks, begun.skills));
}

#[test]
fn no_item_of_a_match_is_told_before_it_is_worked_out() {
    let (db, asked) = (db(), question());
    let (begun, usual) = (unweighed(db, db.book().unwrap(), &asked), usual(db, db.book().unwrap(), &asked));
    assert!(!usual.order.is_empty() && !usual.others.is_empty());
    assert!(begun.order.is_empty() && begun.whole.is_empty() && begun.others.is_empty());
    assert_eq!((&begun.perks, &begun.skills, begun.start), (&usual.perks, &usual.skills, usual.start));
    assert!(!begun.further(db, db.book().unwrap(), &effort()).unwrap().order.is_empty());
}
