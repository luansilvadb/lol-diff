//! Whom a key stops at, what it does only later and how long what it leaves holds: the errors the
//! real fights pointed at, one champion for each.

mod common;

use common::{ability, at, close, hit, kit};
use gamedata::kit::{Ability, BoostStat, ControlKind, Kit, Mechanic, Slot, Target, Timing, When};

fn control(ability: &Ability, kind: ControlKind) -> &gamedata::kit::Control {
    let found = ability.controls.iter().find(|control| control.kind == kind);
    found.unwrap_or_else(|| panic!("no {kind:?} in {:?}", ability.controls))
}

/// The later part of a key: its wait, how far one walks out of it, and what it deals at rank five.
fn later(kit: &Kit, wanted: Slot) -> (f64, Option<f64>, f64, Vec<ControlKind>) {
    let found = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Later { slot, seconds, within, hits, controls } if *slot == wanted => {
            let dealt = hits.iter().map(|hit| at(&hit.formula, 5, 11)).sum();
            Some((*seconds, *within, dealt, controls.iter().map(|control| control.kind).collect()))
        }
        _ => None,
    });
    found.unwrap_or_else(|| panic!("{} {wanted:?}: {:#?}", kit.champion, kit.mechanics))
}

#[test]
fn a_shot_that_stops_at_the_first_enemy_is_for_one_and_still_dodged() {
    for (champion, slot) in
        [("blitzcrank", Slot::Q), ("braum", Slot::Q), ("elise", Slot::E), ("kalista", Slot::Q), ("tahmkench", Slot::Q)]
    {
        let kit = kit(champion);
        let shot = ability(&kit, slot);
        assert_eq!((shot.target, shot.aimed), (Target::Single, true), "{champion}");
    }
    // The blade goes through all of them.
    assert_eq!(ability(&kit("yasuo"), Slot::Q).target, Target::Line);
}

#[test]
fn what_the_record_points_at_is_not_always_whom_it_hits() {
    // The leap is at one enemy and hurts all around; the blink cuts only the closest one.
    assert_eq!(ability(&kit("jarvaniv"), Slot::R).target, Target::Area);
    assert_eq!(ability(&kit("zaahen"), Slot::E).target, Target::Area);
    assert_eq!(ability(&kit("katarina"), Slot::E).target, Target::Single);
}

#[test]
fn a_part_that_comes_later_is_not_dealt_with_the_key() {
    // The chains hurt twice, the second time with the stun, on whoever did not get away in 3 s.
    let morgana = kit("morgana");
    let (seconds, within, dealt, controls) = later(&morgana, Slot::R);
    assert_eq!((seconds, within, controls), (3.0, Some(625.0), vec![ControlKind::Stun]));
    let first = ability(&morgana, Slot::R);
    close(at(&hit(first, "TotalDamage").formula, 5, 11), dealt);
    assert!(!first.controls.iter().any(|control| control.kind == ControlKind::Stun), "{:?}", first.controls);
    // The daggers wait on the ground, each its own time.
    let katarina = kit("katarina");
    assert_eq!((later(&katarina, Slot::Q).0, later(&katarina, Slot::W).0), (1.0, 1.25));
    assert_eq!(ability(&katarina, Slot::Q).hits.len(), 1);
}

#[test]
fn a_second_strike_of_the_same_key_brings_its_control_with_it() {
    let zaahen = kit("zaahen");
    let (seconds, within, dealt, controls) = later(&zaahen, Slot::Q);
    assert_eq!((seconds, within, controls), (1.5, None, vec![ControlKind::KnockUp]));
    close(dealt, 150.0 + 0.4 * 50.0);
    let first = ability(&zaahen, Slot::Q);
    assert!(first.controls.is_empty() && first.hits.iter().all(|hit| hit.source != "SecondHitDamage"));
    // And he comes down from the ultimate a while after the cast.
    close(ability(&zaahen, Slot::R).lands_after.unwrap_or(0.0), 0.6);
}

#[test]
fn what_decays_counts_as_what_it_averages() {
    // 70% at first and nothing two seconds later.
    let braum = kit("braum");
    let slow = control(ability(&braum, Slot::Q), ControlKind::Slow);
    close(slow.strength.as_ref().map_or(0.0, |strength| at(strength, 5, 11)), 0.35);
    // The rush starts at 70%, while the attack speed beside it stays whole.
    let draven = kit("draven");
    let rush = &ability(&draven, Slot::W).boosts;
    let given = |stat| rush.iter().find(|boost| boost.stat == stat).map_or(0.0, |boost| at(&boost.amount, 5, 11));
    close(given(BoostStat::MoveSpeed), 0.35);
    close(given(BoostStat::AttackSpeed), 0.4);
}

#[test]
fn a_shield_says_how_long_it_stands() {
    // By a value beside it, by one of another name, and by the words of whoever wrote the piece.
    let cases = [("azir", Slot::E, 1.5), ("morgana", Slot::E, 5.0), ("jarvaniv", Slot::W, 4.0), ("kled", Slot::R, 2.0)];
    for (champion, slot, wanted) in cases {
        let kit = kit(champion);
        let shields = ability(&kit, slot).hits.iter().filter_map(|hit| hit.seconds.as_ref());
        let seconds: Vec<f64> = shields.map(|seconds| at(seconds, 1, 11)).collect();
        assert!(!seconds.is_empty(), "{champion}");
        seconds.iter().for_each(|found| close(*found, wanted));
    }
}

#[test]
fn shots_of_a_channel_are_spread_over_it() {
    let jhin = kit("jhin");
    let curtain = ability(&jhin, Slot::R);
    let mut shots = curtain.hits.iter().filter(|hit| hit.when == When::Always).peekable();
    assert!(shots.peek().is_some() && shots.all(|hit| matches!(hit.timing, Timing::Over(_))), "{:?}", curtain.hits);
    close(curtain.cast_time, 4.0);
}

#[test]
fn a_mark_that_wants_a_friend_says_so() {
    let passive = kit("kalista").mechanics.into_iter().find_map(|mechanic| match mechanic {
        Mechanic::EveryNth { hits, .. } => hits.into_iter().next(),
        _ => None,
    });
    assert_eq!(passive.map(|hit| hit.when), Some(When::WithAlly));
}

#[test]
fn a_push_and_the_stun_after_it_are_both_there() {
    // A whole second of the wall, and 0.3 s of the shove with 0.25 more at the end of it.
    close(at(&control(ability(&kit("azir"), Slot::R), ControlKind::KnockBack).duration, 1, 11), 1.0);
    close(at(&control(ability(&kit("ksante"), Slot::R), ControlKind::Stun).duration, 1, 11), 0.55);
}
