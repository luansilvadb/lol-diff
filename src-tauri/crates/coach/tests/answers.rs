//! What every answer has to be, whoever plays.

mod common;

use coach::{advise_with, Config, Effort, Lane, Match, Seat};
use common::{effort, holding, midgame, team, world, Draw, World};

fn ask(world: &World, known: &Match) -> coach::Answer {
    advise_with(&world.sheets, &world.typical, known, &effort()).expect("a sheet")
}

fn drawn_match(world: &World, draw: &mut Draw) -> Match {
    let mut mine = team(world, draw, |_| true);
    let me = mine.swap_remove(draw.below(5));
    midgame(me, mine, team(world, draw, |_| true))
}

#[test]
fn my_champion_is_enough() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(5);
    let who = draw.from(&world.champions).id.clone();
    let known = Match {
        me: Seat::of(&who),
        ..Match::default()
    };
    let answer = ask(world, &known);
    assert!(!answer.order.is_empty());
    assert!(!answer.buy_now.buy.is_empty(), "nothing to start with");
    assert!(answer.gain.is_finite() && answer.gain > 0.0);
}

#[test]
fn an_unknown_champion_gets_no_answer_and_an_unknown_enemy_is_no_trouble() {
    let Some(world) = world() else { return };
    let mut known = drawn_match(world, &mut Draw::new(6));
    known.enemies[2].champion = Some("Nobody".to_string());
    assert!(!ask(world, &known).order.is_empty());
    known.me.champion = Some("Nobody".to_string());
    let none = advise_with(&world.sheets, &world.typical, &known, &effort());
    assert!(none.is_none());
}

#[test]
fn the_same_match_gets_the_same_answer_on_any_number_of_threads() {
    let Some(world) = world() else { return };
    let known = drawn_match(world, &mut Draw::new(7));
    let with = |threads: usize| {
        let effort = Effort {
            planner: Config {
                threads,
                ..effort().planner
            },
            ..effort()
        };
        advise_with(&world.sheets, &world.typical, &known, &effort)
    };
    assert_eq!(with(1), with(6));
}

#[test]
fn the_order_the_others_are_listed_in_does_not_matter() {
    let Some(world) = world() else { return };
    let known = drawn_match(world, &mut Draw::new(8));
    let mut turned = known.clone();
    turned.allies.rotate_left(2);
    turned.enemies.rotate_left(3);
    assert_eq!(ask(world, &known).order, ask(world, &turned).order);
}

#[test]
fn no_order_breaks_a_limit_of_the_shop() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(9);
    for _ in 0..3 {
        let known = drawn_match(world, &mut draw);
        let order = ask(world, &known).order;
        let sheet = |id: &u32| world.gear.items.iter().find(|item| item.id == *id);
        let mut held: Vec<(&str, u8)> = Vec::new();
        // The basic pair is on the way to the pair it becomes: never both are held.
        let used = |item: &&gamedata::gear::ItemSheet| {
            let mut later = order.iter().filter_map(sheet);
            !later.any(|other| other.from.contains(&item.id))
        };
        for item in order.iter().filter_map(sheet).filter(used) {
            held.extend(item.limits.iter().map(|l| (l.group.as_str(), l.max)));
        }
        for (group, most) in &held {
            let count = held.iter().filter(|(other, _)| other == group).count();
            assert!(count <= usize::from(*most), "{count} of {group}: {order:?}");
        }
    }
}

#[test]
fn nonsense_from_a_broken_clock_or_purse_still_gets_an_answer() {
    let Some(world) = world() else { return };
    let mut known = drawn_match(world, &mut Draw::new(10));
    known.minute = f64::NAN;
    known.gold = Some(f64::INFINITY);
    known.me.earned = Some(-5.0);
    known.me.level = Some(200);
    known.enemies[0].earned = Some(f64::NAN);
    known.enemies[1].items = holding(&[999_999]);
    let answer = ask(world, &known);
    assert!(answer.gain.is_finite());
}

#[test]
fn the_last_answer_stands_while_nothing_happens() {
    let Some(world) = world() else { return };
    let mut known = drawn_match(world, &mut Draw::new(12));
    let first = ask(world, &known);
    known.previous = Some(first.previous.clone());
    known.minute += 0.5;
    known.in_base = false;
    let again = ask(world, &known);
    assert!(again.kept);
    assert_eq!(again.order, first.order);
    assert!(again.calls < first.calls);
}

#[test]
fn lanes_nobody_told_are_worked_out() {
    let Some(world) = world() else { return };
    let told = drawn_match(world, &mut Draw::new(13));
    let mut untold = told.clone();
    // Whoever is only ever seen in one lane is put there without being told.
    let only = |seat: &Seat| {
        let find = |c: &&gamedata::Champion| Some(&c.id) == seat.champion.as_ref();
        let rates = world.champions.iter().find(find)?.position_rates.as_ref()?;
        Some(rates.values().filter(|rate| **rate > 0.0).count() == 1)
    };
    let seats = untold.allies.iter_mut().chain(&mut untold.enemies);
    let mut hidden = 0;
    for seat in seats.filter(|seat| only(seat) == Some(true)) {
        seat.lane = None;
        hidden += 1;
    }
    assert!(hidden > 0, "nobody drawn plays a single lane");
    assert_eq!(ask(world, &told).order, ask(world, &untold).order);
    assert_eq!(
        told.me.lane.map(|lane| lane == Lane::Top),
        untold.me.lane.map(|l| l == Lane::Top)
    );
}
