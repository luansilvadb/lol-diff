//! An answer stays on screen, whole, until the one to a new question is there. What is one is only
//! told apart by who is in the match.

use super::*;

const LANES: [&str; 3] = ["TOP", "MIDDLE", "BOTTOM"];

/// Garen in a draft with these enemies, each in the next lane.
fn against(enemies: &[&str]) -> ItemQuestion {
    let seat = |(champion, lane): (&&str, &str)| ItemSeat { champion: Some(champion.to_string()), role: Some(lane.into()), ..ItemSeat::default() };
    let mut asked = about("Garen");
    asked.me.role = Some("TOP".into());
    asked.enemies = enemies.iter().zip(LANES).map(seat).collect();
    asked
}

#[test]
fn what_is_on_screen_stays_whole_until_the_new_answer_is_ready() {
    let db = db();
    let (desk, asked, go) = desk(true);
    let ask = |enemies: &[&str], wanted: Progress| desk.before(&over(&db, 1), Asker::Draft, &against(enemies), wanted);
    (0..3).for_each(|_| go.send(()).unwrap());
    let first = ask(&["Zed"], Progress::Whole).unwrap();
    std::thread::scope(|scope| {
        asked.try_iter().for_each(drop);
        let next = scope.spawn(|| ask(&["Zed", "Vi"], Progress::Items));
        asked.recv().unwrap();
        // Nothing of the new answer is there yet: all of the old one is, and says it is being looked at.
        let shown = ask(&["Zed", "Vi"], Progress::Quick).unwrap();
        assert_eq!((&shown.order, &shown.perks, &shown.buy), (&first.order, &first.perks, &first.buy));
        assert!(!shown.settled && !shown.is_generic());
        (0..2).for_each(|_| go.send(()).unwrap());
        assert!(next.join().unwrap().unwrap().settled);
    });
}

#[test]
fn the_same_draft_is_not_worked_out_again_whatever_the_screen_does() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    let ask = |by: Asker, question: &ItemQuestion| desk.before(&over(&db, 1), by, question, Progress::Whole).unwrap();
    let question = against(&["Zed", "Vi"]);
    let first = ask(Asker::Draft, &question);
    asked.try_iter().for_each(drop);
    // Opened again, in the window about one champion, and told in another order.
    let mut turned = question.clone();
    turned.enemies.reverse();
    for (by, again) in [(Asker::Draft, &question), (Asker::Details, &question), (Asker::Page, &question), (Asker::Draft, &turned)] {
        assert_eq!(ask(by, again), first);
    }
    assert_eq!(asked.try_iter().count(), 0);
}

#[test]
fn a_page_holds_on_to_its_own_answers_and_not_to_those_of_a_draft() {
    let db = db();
    let (desk, _asked, _go) = desk(false);
    let ask = |by: Asker, enemies: &[&str], wanted: Progress| desk.before(&over(&db, 1), by, &against(enemies), wanted).unwrap();
    ask(Asker::Draft, &["Zed"], Progress::Items);
    assert!(ask(Asker::Page, &["Vi"], Progress::Quick).order.is_empty(), "nobody asked the page before");
    ask(Asker::Page, &["Vi"], Progress::Items);
    assert_eq!(ask(Asker::Page, &["Darius"], Progress::Quick).order, [1]);
}

#[test]
fn a_match_starts_with_the_answer_its_draft_ended_with() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    // The match is against Garen.
    for (enemies, order) in [(vec!["Zed"], vec![]), (vec!["Garen"], vec![1])] {
        desk.before(&over(&db, 1), Asker::Draft, &against(&enemies), Progress::Items).unwrap();
        let quick = desk.playing(&over(&db, 1), &playing(0.5), Progress::Quick);
        assert_eq!((quick.order, quick.settled), (order, false), "{enemies:?}");
    }
    asked.try_iter().for_each(drop);
    assert!(desk.playing(&over(&db, 1), &playing(0.5), Progress::Items).settled);
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["items Garen 0.5"]);
}

#[test]
fn what_was_brought_against_others_is_there_at_once_and_goes_into_the_match() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    let mut other = about("Garen");
    (other.me.role, other.enemies) = (Some("TOP".into()), about("Darius").enemies);
    desk.before(&over(&db, 1), Asker::Draft, &other, Progress::Runes).unwrap();
    other.enemies = vec![ItemSeat { champion: Some("Darius".into()), ..ItemSeat::default() }];
    let next = desk.before(&over(&db, 1), Asker::Draft, &other, Progress::Quick).unwrap();
    assert_eq!((next.perks.runes, next.equipped), (vec![7], false), "and still to be looked at again");
    asked.try_iter().for_each(drop);
    // Once the match is on nobody chooses runes.
    let quick = desk.playing(&over(&db, 1), &playing(3.0), Progress::Quick);
    let whole = desk.playing(&over(&db, 1), &playing(3.0), Progress::Whole);
    assert_eq!((quick.perks.runes, whole.perks.runes), (vec![7], vec![7]));
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["items Garen 3", "why Garen 3"]);
}

#[test]
fn a_match_opened_in_the_middle_goes_straight_to_what_to_buy() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    let whole = desk.playing(&over(&db, 1), &playing(17.0), Progress::Whole);
    assert!(whole.reasoned);
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["items Garen 17", "why Garen 17"], "and never to the runes");
}

/// The usual build goes with the usual keystone, and this match may have been begun with another.
#[test]
fn a_match_tells_no_item_before_it_worked_one_out() {
    let db = db_of(r#"{"patch":"16.24","cast":{},"ranks":{},"builds":{"Garen":{"TOP":{"start":[],"order":[1],"runes":[],"shards":[],"spells":[],"skills":""}}}}"#);
    let (desk, _asked, _go) = desk(false);
    let before = desk.before(&over(&db, 1), Asker::Page, &against(&[]), Progress::Quick).unwrap();
    assert_eq!(before.order, [1], "there is a usual build");
    assert!(desk.playing(&over(&db, 1), &playing(0.5), Progress::Quick).order.is_empty());
    desk.playing(&over(&db, 1), &playing(0.5), Progress::Items);
    assert_eq!(desk.playing(&over(&db, 1), &playing(0.5), Progress::Quick).order, [1]);
}

#[test]
fn a_match_begun_with_another_keystone_does_not_start_with_the_items_of_its_draft() {
    // Nobody who brings 8 buys what the draft ends with.
    let db = db_of(r#"{"patch":"16.24","cast":{},"builds":{},"ranks":{},"tested":{"choices":{"Garen":{"TOP":[[[8,3071]],[]]}}}}"#);
    for (keystone, order) in [(8, vec![]), (7, vec![3071])] {
        let solve = |_: &Over, plan: Plan, _: &Stop| Some(Plan { equipped: true, settled: true, order: vec![3071], buy: Some(Vec::new()), ..plan });
        let desk = Desk { solve: Box::new(solve), ..Desk::default() };
        desk.before(&over(&db, 1), Asker::Draft, &against(&["Garen"]), Progress::Items).unwrap();
        let mut request = playing(0.5);
        request.me.keystone = Some(f64::from(keystone));
        assert_eq!(desk.playing(&over(&db, 1), &request, Progress::Quick).order, order, "{keystone}");
    }
}
