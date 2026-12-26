//! Who gets an answer, and how many times the fights are run for it. The fights themselves are
//! stood in for.

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;

use ::engine::plan::{ItemSeat, Perks};
use ::engine::Db;

use super::*;

#[path = "desk_failures.rs"]
mod failures;

fn db() -> Db {
    let champion = r#"[{"id":"Garen","key":86,"tags":["Fighter"],"resource":"NONE","info":{},"stats":{},"positions":["TOP"],
        "positionRates":null,"archetypes":[],"damageType":"AD","attackType":"MELEE","ratings":{},"traits":{},"scaling":
        {"ap":0,"ad":0,"attack":0,"onHit":0,"attackSpeed":0,"crit":0,"critChance":0},"spells":[],"passiveIcon":"","icon":""}]"#;
    let files = HashMap::from([
        ("champions.json", champion),
        ("kits.json", "{}"),
        ("gear.json", r#"{"patch":"16.24","items":[],"runes":[],"shards":[],"spells":[]}"#),
        ("typical.json", r#"{"patch":"16.24","cast":{},"builds":{},"ranks":{}}"#),
    ]);
    Db::read(|file| files.get(file).map(ToString::to_string))
}

fn over(db: &Db, release: u32) -> Over<'_> {
    Over { id: (release, 1), db, book: db.book().unwrap() }
}

fn about(champion: &str) -> ItemQuestion {
    let me = ItemSeat { champion: Some(champion.into()), ..ItemSeat::default() };
    ItemQuestion { me, ..ItemQuestion::default() }
}

fn playing(minute: f64) -> MatchRequest {
    let request = format!(
        r#"{{"me":{{"championId":"Garen","name":"me","position":"TOP","items":[],"level":6,"gold":500}},
            "allies":[],"enemies":[{{"championId":"Garen","position":"TOP","items":[],"level":6}}],"buildGold":500,"minute":{minute}}}"#
    );
    serde_json::from_str(&request).unwrap()
}

/// A desk whose work is written down and, when held, waits to be let go.
fn desk(held: bool) -> (Desk, Receiver<String>, Sender<()>) {
    let ((told, asked), (go, wait)) = (channel(), channel::<()>());
    let (told, wait) = (Mutex::new(told), Mutex::new(wait));
    let solve = move |_: &Over, plan: Plan, stop: &Stop| {
        let step = if plan.settled { "why" } else if plan.equipped { "items" } else { "runes" };
        let name = plan.question.me.champion.clone().unwrap_or_default();
        told.lock().unwrap().send(format!("{step} {name} {}", plan.question.minute)).unwrap();
        if held {
            wait.lock().unwrap().recv_timeout(Duration::from_secs(20)).unwrap();
        }
        let done = match step {
            "runes" => Plan { equipped: true, perks: Perks { runes: vec![7], ..Perks::default() }, ..plan },
            _ => Plan { reasoned: plan.settled, settled: true, order: vec![1], ..plan },
        };
        (!stop.pulled()).then_some(done)
    };
    (Desk { solve: Box::new(solve), ..Desk::default() }, asked, go)
}

// Until the screen has given out this many tickets.
fn tickets(desk: &Desk, by: Asker, count: u64) {
    while desk.state.lock().unwrap().newest[by as usize] < count {
        std::thread::yield_now();
    }
}

#[test]
fn ten_champions_passed_over_are_one_answer() {
    let db = db();
    let (desk, asked, go) = desk(true);
    let ask = |name: &'static str| desk.before(&over(&db, 1), Asker::Page, &about(name), Progress::Runes);
    std::thread::scope(|scope| {
        let first = scope.spawn(|| ask("A"));
        assert_eq!(asked.recv().unwrap(), "runes A 0");
        let passed: Vec<_> = (2..)
            .zip(["B", "C", "D"])
            .map(|(ticket, name)| {
                let waiting = scope.spawn(move || ask(name));
                tickets(&desk, Asker::Page, ticket);
                waiting
            })
            .collect();
        let last = scope.spawn(|| ask("E"));
        tickets(&desk, Asker::Page, 5);
        for waiting in passed {
            assert!(matches!(waiting.join().unwrap(), Err(Error::Superseded)));
        }
        go.send(()).unwrap();
        go.send(()).unwrap();
        // What was being worked out was called off: the last one does not wait for it to end.
        assert!(matches!(first.join().unwrap(), Err(Error::Superseded)));
        assert!(last.join().unwrap().unwrap().equipped);
    });
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["runes E 0"]);
}

#[test]
fn what_was_answered_is_kept_until_another_base_comes() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    let ask = |release: u32, wanted: Progress| desk.before(&over(&db, release), Asker::Draft, &about("Garen"), wanted).unwrap();
    assert!(!ask(1, Progress::Quick).settled, "at once, and without any work");
    assert!(ask(1, Progress::Whole).reasoned);
    assert!(ask(1, Progress::Quick).reasoned, "all of it is there at once now");
    ask(1, Progress::Items);
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["runes Garen 0", "items Garen 0", "why Garen 0"]);
    ask(2, Progress::Items);
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["runes Garen 0", "items Garen 0"]);
}

#[test]
fn whoever_waited_for_the_same_answer_does_not_work_it_out_again() {
    let db = db();
    let (desk, asked, _go) = desk(false);
    for round in 0..300 {
        let ask = &|by: Asker| desk.before(&over(&db, 1), by, &about(&round.to_string()), Progress::Runes).unwrap();
        let all = [Asker::Page, Asker::Draft, Asker::Details];
        std::thread::scope(|scope| all.into_iter().for_each(|by| drop(scope.spawn(move || ask(by)))));
        assert_eq!(asked.try_iter().count(), 1, "round {round}");
    }
}

#[test]
fn one_screen_does_not_end_the_wait_of_another() {
    let db = db();
    let (desk, asked, go) = desk(true);
    std::thread::scope(|scope| {
        let ask = |by: Asker, name: &'static str| desk.before(&over(&db, 1), by, &about(name), Progress::Runes);
        let page = scope.spawn(move || ask(Asker::Page, "A"));
        asked.recv().unwrap();
        let draft = scope.spawn(move || ask(Asker::Draft, "B"));
        tickets(&desk, Asker::Draft, 1);
        let details = scope.spawn(move || ask(Asker::Details, "C"));
        tickets(&desk, Asker::Details, 1);
        (0..3).for_each(|_| go.send(()).unwrap());
        assert!([page, draft, details].into_iter().all(|waiting| waiting.join().unwrap().is_ok()));
    });
}

#[test]
fn a_match_answers_its_latest_question_and_a_new_match_starts_afresh() {
    let db = db();
    let (desk, asked, go) = desk(true);
    let ask = |minute: f64, wanted: Progress| desk.playing(&over(&db, 1), &playing(minute), wanted);
    std::thread::scope(|scope| {
        let first = scope.spawn(|| ask(10.0, Progress::Items));
        assert_eq!(asked.recv().unwrap(), "items Garen 10");
        assert!(!ask(10.8, Progress::Quick).settled, "the wait is somebody else's");
        let second = scope.spawn(|| ask(10.8, Progress::Items));
        go.send(()).unwrap();
        go.send(()).unwrap();
        // By then the first one asks about the past: it gets the newer answer too.
        assert_eq!(second.join().unwrap().question.minute, 10.8);
        assert!(first.join().unwrap().settled);
    });
    assert_eq!(asked.try_iter().collect::<Vec<_>>(), ["items Garen 10.8"]);
    let carried = ask(15.0, Progress::Quick);
    assert_eq!((carried.order, carried.settled), (vec![1], false), "in between, the last one is on the screen");
    assert_eq!(ask(0.5, Progress::Quick).order, Vec::<u32>::new());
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
fn what_is_asked_again_is_not_called_off() {
    let db = db();
    let (desk, asked, go) = desk(true);
    let ask = || desk.before(&over(&db, 1), Asker::Page, &about("Garen"), Progress::Runes);
    std::thread::scope(|scope| {
        let first = scope.spawn(ask);
        asked.recv().unwrap();
        let again = scope.spawn(ask);
        tickets(&desk, Asker::Page, 2);
        go.send(()).unwrap();
        assert!(first.join().unwrap().is_ok() && again.join().unwrap().is_ok());
    });
    assert_eq!(asked.try_iter().count(), 0);
}
