//! How long a key takes and what it throws, read by the names the game gives them.

mod common;

use common::{ability, at, close, hit, kit};
use gamedata::kit::{BoostStat, Factor, Mechanic, Slot, Stat, Trigger, When, Whom};

fn cast(champion: &str, slot: Slot) -> f64 {
    ability(&kit(champion), slot).cast_time
}

#[test]
fn a_cast_time_comes_from_the_record_that_names_it() {
    // Shunpo pauses for 0.15 s.
    close(cast("katarina", Slot::E), 0.15);
    assert!(!kit("katarina").abilities.iter().any(|a| a.unresolved.iter().any(|left| left.what.contains("cast"))));
}

#[test]
fn a_cast_shortened_by_attack_speed_says_how_long_it_is_with_each() {
    let kaisa = kit("kaisa");
    let charge = ability(&kaisa, Slot::E);
    // 1.2 s with none, 0.6 s at best.
    close(charge.cast_time, 1.2);
    let quicker = charge.quicker_cast.as_ref().expect("attack speed shortens it");
    close(at(quicker, 1, 1), 1.2);
    let with = |bonus: f64| {
        quicker.value(1, 1, &|factor: &Factor| match factor {
            Factor::Stat(of) if of.stat == Stat::AttackSpeed => bonus,
            _ => 0.0,
        })
    };
    close(with(0.5), 1.0);
    close(with(3.0), 0.6);
    // She runs for as long as she charges, whatever that takes.
    let speed = charge.boosts.iter().find(|b| b.stat == BoostStat::MoveSpeed).expect("a bonus to move");
    assert_eq!(speed.duration.as_ref(), Some(quicker));
}

#[test]
fn three_volleys_take_the_first_cast_and_two_more() {
    let gwen = kit("gwen");
    let needles = ability(&gwen, Slot::R);
    // 0.25 s, and 0.5 s for each time she uses it again.
    close(needles.cast_time, 0.25 + 2.0 * 0.5);
}

#[test]
fn a_dash_with_each_attack_has_its_length_and_what_sets_it_off() {
    let kalista = kit("kalista");
    let hop = ability(&kalista, Slot::P).dash.expect("she hops");
    assert_eq!(hop.with, Some(Trigger::Attack));
    // 300 with the best boots and 240 without any.
    assert_eq!((hop.distance, hop.barefoot), (Some(300.0), Some(240.0)));
}

#[test]
fn an_ultimate_says_under_what_health_it_kills() {
    // The line Urgot's saw kills under, a quarter of the health at every rank.
    let below = kit("urgot").mechanics.iter().find_map(|m| match m {
        Mechanic::Execute { slot: Slot::R, below } => Some(at(below, 3, 16)),
        _ => None,
    });
    close(below.expect("it kills outright"), 0.25);
}

#[test]
fn what_reaches_as_far_as_the_rest_of_its_key_says_nothing_of_it() {
    let taric = kit("taric");
    let heal = hit(ability(&taric, Slot::Q), "HealingPerStack");
    assert_eq!(heal.when, When::Always);
    assert_eq!(ability(&taric, Slot::Q).whom(&heal.source), Whom::Team);
    assert_eq!(ability(&taric, Slot::Q).within(&heal.source), None);
}
