//! What is left of an answer when the engine fails on it, and what a "?" asks the desk.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::*;

// The step it fails at, and the folder its failures go to.
fn failing(at: &'static str) -> (Desk, PathBuf) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-failures").join(at);
    let _ = std::fs::remove_dir_all(&folder);
    let solve = move |_: &Over, plan: Plan, _: &Stop| match plan.equipped {
        false if at == "runes" => panic!("a fight went wrong"),
        false => Some(Plan { equipped: true, perks: Perks { runes: vec![7], ..Perks::default() }, ..plan }),
        true => panic!("a fight went wrong"),
    };
    (Desk { solve: Box::new(solve), failures: Failures::new(folder.clone(), "1.2.3".into()), ..Desk::default() }, folder)
}

fn kept(folder: &Path) -> Vec<Value> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    files.map(|file| serde_json::from_str(&std::fs::read_to_string(file.path()).unwrap()).unwrap()).collect()
}

#[test]
fn a_failure_leaves_what_there_was_and_is_kept_for_looking_into() {
    let db = db();
    for (at, runes) in [("runes", vec![]), ("items", vec![7])] {
        let (desk, folder) = failing(at);
        let usual = desk.before(&over(&db, 1), Asker::Page, &about("Garen"), Progress::Quick).unwrap();
        // Nobody waits for ever, and the next question tries again.
        for tried in 1..=2 {
            let plan = desk.before(&over(&db, 1), Asker::Page, &about("Garen"), Progress::Whole).unwrap();
            assert_eq!((&plan.order, &plan.perks.runes, plan.failed), (&usual.order, &runes, true));
            assert!(plan.is_generic(), "what is usual is not told as an answer");
            assert_eq!(kept(&folder).len(), tried);
        }
        assert!(desk.state.lock().unwrap().busy.is_none());
        let kept = kept(&folder);
        assert_eq!((kept[0]["app"].as_str(), kept[0]["base"]["release"].as_u64()), (Some("1.2.3"), Some(1)));
        assert!(kept[0]["error"].as_str().unwrap().contains("a fight went wrong"));
        let question: ItemQuestion = serde_json::from_value(kept[0]["question"].clone()).unwrap();
        assert_eq!(question, about("Garen"), "the same question can be asked again");
    }
}

#[test]
fn a_match_goes_on_after_a_failure() {
    let db = db();
    let (desk, folder) = failing("match");
    for minute in [10.0, 14.0] {
        let plan = desk.playing(&over(&db, 1), &playing(minute), Progress::Whole);
        assert_eq!((plan.question.minute, plan.settled, plan.failed), (minute, true, true));
    }
    assert_eq!(kept(&folder).len(), 2, "another moment is another try");
}

#[test]
fn a_question_mark_knows_at_once_what_the_recommendation_found_out() {
    let db = db();
    let (desk, _asked, _go) = desk(false);
    let plan = desk.before(&over(&db, 1), Asker::Page, &about("Garen"), Progress::Whole).unwrap();
    let request = WhyRequest { question: plan.asked(), order: plan.order, item: None };
    // The fights are stood in for, so nothing was found out; asked for whole, nothing is known of
    // items without a sheet either.
    for whole in [false, true] {
        assert!(!desk.why(&over(&db, 1), &request, whole).unwrap().known);
    }
    assert!(desk.state.lock().unwrap().busy.is_none());
}
