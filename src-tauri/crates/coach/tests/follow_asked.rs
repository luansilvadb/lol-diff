//! What the engine is told of a decision, and what it is not.

mod common;

use advisor::Lane;
use coach::follow::{ask, draft, drawn, hidden, of_item, of_rune, situation, Decision, Kind, Made};
use common::decided::{decisions, World, OTHER, SEED, USUAL};
use common::world;

const PLAIN: World = World {
    worth: 0.0,
    lead: 0.0,
    greedy: 0.0,
};

fn decision() -> Decision {
    let mut one = decisions(PLAIN, 1, 1).remove(0);
    one.skill = "123114121".to_string();
    one.runes = vec![1, 2, 3, 4, 5, 6];
    one.spells = vec![4, 14];
    one.before = [1, 2, 3];
    one
}

#[test]
fn the_engine_is_told_nothing_of_what_came_next() {
    let one = decision();
    let mut later = one.clone();
    later.pick = 99;
    later.win = 1 - one.win;
    later.done = 1234.0;
    later.lead = [Some(9999.0); 3];
    later.until = [9, 9, 9];
    later.after = [9, 9, 9];
    later.skill += "33333";
    let same = |of: &dyn Fn(&Decision) -> coach::Match| {
        format!("{:?}", of(&one)) == format!("{:?}", of(&later))
    };
    assert!(same(&situation) && same(&draft));
}

#[test]
fn the_ten_are_told_as_they_stood() {
    let mut one = decision();
    one.me = 7;
    one.people[7].items = vec![1001];
    let known = situation(&one);
    assert_eq!((known.allies.len(), known.enemies.len()), (4, 5));
    assert_eq!(known.me.champion.as_deref(), Some("Champion7"));
    assert_eq!(known.me.lane, Some(Lane::Middle));
    assert_eq!(known.me.items.map(|all| all.len()), Some(1));
    assert_eq!(
        (known.me.ranks, known.me.score),
        (Some([5, 2, 1, 1]), Some([1, 2, 3]))
    );
    assert_eq!(known.enemies[0].champion.as_deref(), Some("Champion0"));
    // Before the match there is nothing but who plays what.
    let before = draft(&one);
    assert_eq!(
        (before.minute, before.me.earned, before.me.level),
        (0.0, None, None)
    );
    assert!(before.me.runes.is_none() && before.me.items.is_none());
    assert!(before
        .enemies
        .iter()
        .all(|one| one.champion.is_some() && one.items.is_none()));
}

#[test]
fn matches_are_dealt_in_two_halves() {
    let count = (0..10_000).filter(|&game| hidden(game, SEED)).count();
    assert!((4800..5200).contains(&count), "{count}");
    assert_ne!(
        (0..64).map(|game| hidden(game, 1)).collect::<Vec<_>>(),
        (0..64).map(|game| hidden(game, 2)).collect::<Vec<_>>()
    );
    // Asking for more goes on from the same ones.
    assert_eq!(drawn(500, 40, 3)[..10], drawn(500, 10, 3)[..]);
}

#[test]
fn what_most_people_do_is_counted_in_the_other_half() {
    let mut all = vec![(Lane::Top, 1, false, USUAL); 150];
    all.extend(vec![(Lane::Top, 1, true, OTHER); 150]);
    all.extend(vec![(Lane::Middle, 1, true, 7); 20]);
    all.extend(vec![(Lane::Top, 1, true, 7); 50]);
    let made = Made::counted(all.into_iter());
    let usual = |lane: Lane, half: bool| made.usual(lane, 1, half, |_| true);
    assert_eq!(usual(Lane::Top, false), Some(OTHER));
    assert_eq!(usual(Lane::Top, true), Some(USUAL));
    // Too few in a lane, and the champion speaks for it.
    assert_eq!(usual(Lane::Middle, false), Some(OTHER));
    assert_eq!(made.usual(Lane::Top, 1, false, |id| id != OTHER), Some(7));
    assert_eq!((made.times(1, USUAL), made.times(2, USUAL)), (150, 0));
    assert_eq!(made.share(Lane::Top, 1, false, OTHER), 0.75);
    // Where nothing else was ever made there, there is nothing to be held against.
    assert_eq!(made.usual(Lane::Top, 1, true, |id| id != USUAL), None);
}

#[test]
fn every_kind_of_effect_is_read_off_the_sheets() {
    let Some(world) = world() else { return };
    let mut found: Vec<Kind> = world.sheets.items().flat_map(of_item).collect();
    found.extend(world.sheets.runes().flat_map(of_rune));
    for kind in Kind::ALL {
        assert!(found.contains(&kind), "{kind:?}");
    }
}

#[test]
fn what_else_is_valued_does_not_change_what_the_engine_goes_for() {
    let Some(world) = world() else { return };
    let mut all = decisions(PLAIN, 6, 2);
    let mut at = 0;
    for someone in all.iter_mut().flat_map(|one| &mut one.people) {
        at += 7;
        someone.champion = world.champions[at % world.champions.len()].id.clone();
    }
    let known = (&world.sheets, &world.typical);
    let of = |others: &[u32]| {
        let asked: Vec<(&Decision, Vec<u32>)> =
            all.iter().map(|one| (one, others.to_vec())).collect();
        ask(known, &asked, 2)
    };
    let alone = of(&[]);
    let legendary = world
        .sheets
        .items()
        .find(|item| item.id == 3157)
        .map(|item| item.id);
    let beside = of(&legendary.into_iter().collect::<Vec<_>>());
    for (one, other) in alone.iter().zip(&beside) {
        let (one, other) = (one.as_ref().unwrap(), other.as_ref().unwrap());
        assert!(one.best.is_some(), "{one:?}");
        assert_eq!(one.best, other.best);
        assert!(legendary.is_none_or(|id| other.close.iter().any(|(there, _)| *there == id)));
        assert!(other.close.starts_with(&one.close));
    }
}
