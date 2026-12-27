//! The next item is found as a station on an old radio: then it stays, and only something that
//! happened in the match looks for another.

mod common;

use advisor::{advise, Advice, Catalog, Judge, Owned, Previous, Request};
use common::*;

/// In no path here: it is not among the candidates.
const STRAY: u32 = 4;
const STRAY_PART: u32 = 40;

type Event = (&'static str, fn(&mut Request));

fn shelf() -> Catalog {
    catalog(vec![
        part(10, 1200),
        part(20, 1200),
        part(30, 1200),
        part(STRAY_PART, 1200),
        made(1, 3000, &[(10, 1200)]),
        made(2, 3000, &[(20, 1200)]),
        made(3, 3000, &[(30, 1200)]),
        made(STRAY, 3000, &[(STRAY_PART, 1200)]),
    ])
}

fn worth(first: f64, second: f64, third: f64) -> impl Judge {
    sum(&[(1, first), (2, second), (3, third), (10, 1.0), (20, 1.0)])
}

/// What the fights say by the end: anything but the first item.
fn turned() -> impl Judge {
    worth(1.0, 25.0, 9.0)
}

fn asked(minute: f64, previous: &Previous) -> Request {
    Request {
        candidates: Some(vec![1, 2, 3]),
        previous: Some(previous.clone()),
        ..request(minute, 0.0, 1.0)
    }
}

fn first() -> Advice {
    let nothing = Request {
        previous: None,
        ..asked(8.0, &Previous::default())
    };
    let first = advise(&shelf(), &worth(12.0, 9.0, 5.0), &nothing, &config());
    assert_eq!(first.order, [1, 2, 3]);
    first
}

fn bought(request: &mut Request, id: u32) {
    let since = request.player.minute;
    request.player.owned.push(Owned { id, since });
}

fn told(judge: &impl Judge, request: &Request) -> Advice {
    advise(&shelf(), judge, request, &config())
}

#[test]
fn time_and_gold_never_change_the_next_item() {
    let first = first();
    let mut last = first.previous.clone();
    for step in 1..=20 {
        let mut now = asked(8.0 + f64::from(step), &last);
        now.player.gold = 150.0 * f64::from(step);
        let answer = told(&turned(), &now);
        assert_eq!(answer.order[0], 1, "minute {}", now.player.minute);
        if step < 5 {
            assert_eq!(answer.order, first.order);
        }
        last = answer.previous;
    }
}

#[test]
fn a_tower_or_five_minutes_change_only_what_comes_after_the_next_item() {
    let first = first();
    let judge = worth(1.0, 4.0, 25.0);
    let mut tower = asked(9.0, &first.previous);
    tower.situation.towers_down = 1;
    for later in [tower, asked(13.5, &first.previous)] {
        assert_eq!(told(&judge, &later).order, [1, 3, 2]);
    }
    assert_eq!(told(&judge, &asked(12.5, &first.previous)).order, [1, 2, 3]);
}

#[test]
fn with_nothing_of_it_bought_each_real_event_may_change_the_next_item() {
    let first = first();
    let events: [Event; 5] = [
        ("an enemy finished an item", |now| {
            now.situation.enemy_items = 1
        }),
        ("the enemies got far ahead", |now| {
            now.situation.gold_lead = -2000.0
        }),
        ("one enemy got far ahead", |now| {
            now.situation.leads = vec![1800.0]
        }),
        ("an item off the path", |now| bought(now, STRAY)),
        ("a part off the path", |now| bought(now, STRAY_PART)),
    ];
    for (name, happen) in events {
        let mut now = asked(9.0, &first.previous);
        happen(&mut now);
        let answer = told(&turned(), &now);
        assert_eq!((answer.kept, answer.order[0]), (false, 2), "{name}");
        // By the fights of before there is nothing to change.
        assert_eq!(told(&worth(12.0, 9.0, 5.0), &now).order[0], 1, "{name}");
    }
    let mut little = asked(9.0, &first.previous);
    little.situation.gold_lead = -900.0;
    bought(&mut little, 20);
    assert_eq!(told(&turned(), &little).order, first.order);
}

#[test]
fn with_a_part_of_it_bought_the_next_item_stays_until_it_is_done() {
    let first = first();
    let mut now = asked(9.0, &first.previous);
    now.situation.enemy_items = 3;
    now.situation.gold_lead = -6000.0;
    bought(&mut now, 10);
    bought(&mut now, STRAY_PART);
    let half = told(&turned(), &now);
    assert_eq!(half.order[0], 1);
    // Once done, what was weighed with all that is next.
    let mut done = asked(12.0, &half.previous);
    bought(&mut done, 1);
    assert_eq!(told(&turned(), &done).order, half.order[1..]);
}

#[test]
fn a_change_does_not_go_back_without_another_event() {
    let mut now = asked(9.0, &first().previous);
    now.situation.enemy_items = 1;
    let changed = told(&turned(), &now);
    assert_eq!(changed.order[0], 2);
    // The fights say again what they said at first.
    let before = worth(12.0, 9.0, 5.0);
    let mut again = asked(10.0, &changed.previous);
    again.situation = now.situation.clone();
    assert_eq!(told(&before, &again).order, changed.order);
    again.situation.enemy_items = 2;
    let big = worth(25.0, 2.0, 1.0);
    assert_eq!(told(&big, &again).order[0], 1);
}

#[test]
fn what_was_bought_off_the_path_still_counts_when_the_pause_after_it_ends() {
    let mut now = asked(9.0, &first().previous);
    bought(&mut now, STRAY);
    now.last_purchase = Some(9.0);
    let held = told(&turned(), &now);
    assert_eq!(held.order[0], 1);
    let mut later = asked(9.7, &held.previous);
    later.player.owned = now.player.owned.clone();
    later.last_purchase = Some(9.0);
    assert_eq!(told(&turned(), &later).order[0], 2);
}

#[test]
fn a_slow_drift_adds_up_to_an_event() {
    let mut last = first().previous;
    let mut firsts = Vec::new();
    // Each time a little more, and by the end a lead that counts even late.
    for (minute, lead) in [(14.0, -1000.0), (20.0, -2000.0), (26.0, -3300.0)] {
        let mut now = asked(minute, &last);
        now.situation.gold_lead = lead;
        let answer = told(&turned(), &now);
        firsts.push(answer.order[0]);
        last = answer.previous;
    }
    assert_eq!(firsts, [1, 1, 2]);
}

#[test]
fn a_lead_that_is_much_early_on_is_no_event_late() {
    let previous = first().previous;
    let next = |minute: f64| {
        let mut now = asked(minute, &previous);
        now.situation.gold_lead = -1800.0;
        told(&turned(), &now).order[0]
    };
    assert_eq!((next(9.0), next(26.0)), (2, 1));
}
