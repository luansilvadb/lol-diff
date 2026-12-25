//! What losing health costs, against what the same loss cost in real fights: next to nothing while
//! over a third of the bar is left, almost a death when hardly any is, and hardly a thing once it
//! has been got back.

mod common;

use combat::{simulate_tuned, Ability, Aim, Fighter, Outcome, PacketEffect, Scene, Tuning};
use common::by_hand::{self, cost, dead};
use common::dummy::{all_of, dummy, endless, instant_bolt, near, packet};
use common::{body, ranged};

/// Seconds of margin a death is worth.
const DEATH: f64 = 20.0;

/// Loses this part of its bar at once, right at the start, and nothing after.
fn hit(part: f64) -> Fighter {
    let mut foe = dummy();
    foe.abilities = vec![instant_bolt(1.0e4 * part, 1000.0)];
    foe
}

fn victim() -> Fighter {
    ranged(1.0e4, 0.0, 0.0, 5000.0)
}

fn lost(part: f64) -> f64 {
    -all_of(&[victim()], &[hit(part)]).margin / DEATH
}

#[test]
fn it_is_what_the_replays_tell_of_ending_with_that_much() {
    for part in [0.1, 0.25, 0.4, 0.55, 0.7, 0.85, 0.95] {
        near(100.0 * lost(part), 100.0 * cost(part), 0.5);
    }
    // In deaths: a scratch, half the bar, and all but a tenth of it.
    assert!(lost(0.15) < 0.02, "{:.3}", lost(0.15));
    assert!((0.15..0.3).contains(&lost(0.5)), "{:.3}", lost(0.5));
    assert!(lost(0.9) > 0.85, "{:.3}", lost(0.9));
}

#[test]
fn every_bit_of_health_counts_and_none_of_it_all_at_once() {
    let mut last = (0.0, 0.0);
    for n in 1..100 {
        let now = lost(f64::from(n) / 100.0);
        let step = now - last.0;
        // More for each hundredth than for the one before, up to where some are sure to be dead.
        assert!(step > 0.0 && step < 0.04, "{n}%: {step:.4}");
        assert!(
            n > 60 || step > last.1,
            "{n}%: {step:.4} after {:.4}",
            last.1
        );
        last = (now, step);
    }
}

#[test]
fn health_got_back_costs_no_more_than_who_died_meanwhile() {
    for part in [0.3, 0.6] {
        let mut healing = victim();
        // Back to a full bar in twenty of the thirty seconds: a twentieth of what the blow took is
        // back by the time the last of it is out.
        healing.stats.health_per_5 = 2.5e3 * part;
        let back = -all_of(&[healing], &[hit(part)]).margin / DEATH;
        // In the fights in which the blow was a good deal harder, not all of it is back by the end.
        let (fell, missing) = (dead(0.95 * part), part / (1.0 + part));
        let low = by_hand::near(missing, 1.0 + part) - dead(missing);
        near(100.0 * back, 100.0 * (fell + 0.9 * low * (1.0 - fell)), 1.5);
        assert!(back < 0.7 * lost(part), "{back:.3} of {:.3}", lost(part));
    }
}

#[test]
fn a_heal_saves_as_many_as_the_same_health_on_the_bar() {
    // 6000 of damage a little at a time, against 10000 of health and against 7000 and a heal of
    // 3000 that comes once that much is missing: who falls is who takes more than 10000, one way or
    // the other.
    let foe = ranged(1.0e4, 200.0, 1.0, 5000.0);
    let mut healed = victim();
    healed.stats.health = 7.0e3;
    healed.abilities = vec![Ability {
        cooldown: 1000.0,
        lands_after: 17.0,
        packets: vec![packet(PacketEffect::Heal, 3.0e3, Aim::Caster)],
        ..Ability::default()
    }];
    let deaths = |mine: Fighter| all_of(&[mine], std::slice::from_ref(&foe)).mine[0].deaths;
    let (whole, healed) = (deaths(victim()), deaths(healed));
    assert!((0.1..0.25).contains(&whole), "{whole:.3}");
    near(healed, whole, 0.02);
}

#[test]
fn who_comes_in_hurt_has_that_much_less_to_lose() {
    // The wounds are no death of this fight, but half the damage now takes as many down.
    let mut hurt = victim();
    hurt.current_health = Some(5.0e3);
    let deaths =
        |mine: &Fighter, part| all_of(std::slice::from_ref(mine), &[hit(part)]).mine[0].deaths;
    near(deaths(&hurt, 0.0), 0.0, 1.0e-9);
    near(deaths(&hurt, 0.3), deaths(&victim(), 0.6), 0.01);
}

#[test]
fn leaving_a_lane_low_costs_a_third_of_leaving_a_fight_low() {
    let at = |scene, part: f64| {
        // A lane starts with something already missing: this one says it does not.
        let mut mine = victim();
        mine.current_health = Some(1.0e4);
        let sides = [mine, hit(part)];
        let found = simulate_tuned(scene, &sides[..1], &sides[1..], &endless());
        -found.map_or(f64::NAN, |o| o.margin) / DEATH
    };
    // Apart from the deaths themselves, which cost the same anywhere.
    let close = |scene, part| at(scene, part) - dead(part);
    for part in [0.4, 0.6, 0.8] {
        let ratio = close(Scene::Lane, part) / close(Scene::TeamFight, part);
        near(100.0 * ratio, 100.0 * 0.33 / 0.9, 2.0);
    }
}

#[test]
fn of_two_alike_each_falls_to_the_other_in_half_of_the_fights() {
    let one = [ranged(1500.0, 100.0, 1.0, 1000.0)];
    let found = all_of(&one, &one);
    near(found.mine[0].deaths, 0.5, 0.02);
    near(found.theirs[0].deaths, 0.5, 0.02);
}

#[test]
fn nobody_told_otherwise_comes_to_a_trade_with_a_full_bar() {
    let at = |scene, share: Option<f64>| -> Outcome {
        let mut mine = ranged(1500.0, 100.0, 1.0, 550.0);
        mine.current_health = share.map(|share| share * 1500.0);
        match simulate_tuned(scene, &[mine], &[body(1000.0)], &Tuning::default()) {
            Ok(outcome) => outcome,
            Err(error) => panic!("{error}"),
        }
    };
    let foe = |scene| simulate_tuned(scene, &[dummy()], &[victim()], &endless());
    assert!(foe(Scene::Lane).is_ok());
    assert_eq!(at(Scene::Lane, None), at(Scene::Lane, Some(0.85)));
    assert_eq!(at(Scene::Encounter, None), at(Scene::Encounter, Some(1.0)));
}
