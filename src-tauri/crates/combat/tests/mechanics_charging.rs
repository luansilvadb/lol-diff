//! A charge stood still for: seen coming all along, and its caster walks nowhere meanwhile.

mod common;

use combat::{DamageType, Fighter};
use common::body;
use common::dummy::{all_of, near};

/// One aimed use of 100 true damage, two seconds in the making.
fn charger(rooted: f64) -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.stats.attack_range = 1000.0;
    fighter.stats.move_speed = 340.0;
    let mut ability = common::bolt(DamageType::True, 100.0, 1.0e6, 1000.0);
    (ability.cast_time, ability.rooted) = (2.0, rooted);
    ability.aimed = true;
    ability.width = 120.0;
    fighter.abilities = vec![ability];
    fighter
}

fn walker() -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.stats.attack_range = 1000.0;
    fighter.stats.move_speed = 340.0;
    fighter
}

fn landed(mine: Fighter, target: Fighter) -> f64 {
    all_of(&[mine], &[target]).mine[0].damage_dealt
}

/// What lands of a shot seen coming for `seconds`, out of 120 of width and 65 of body.
fn by_hand(seconds: f64) -> f64 {
    let walked = combat::Tuning::default().dodging * 340.0 * seconds;
    100.0 / (1.0 + (walked / 185.0).powi(2))
}

#[test]
fn a_charge_stood_still_for_is_seen_coming_all_along() {
    // Turning to its target all the while, each blow is only seen for the last moment.
    near(landed(charger(0.0), walker()), by_hand(1.0), 0.01);
    near(landed(charger(2.0), walker()), by_hand(2.0), 0.01);
}

#[test]
fn whoever_stands_still_for_a_charge_cannot_walk_out_of_a_shot() {
    // One who charges all the time, and a shot at it that could be walked out of.
    let shot_at = |rooted: f64| {
        let mut sniper = charger(0.0);
        sniper.abilities[0].cooldown = 4.0;
        sniper.abilities[0].cast_time = 0.5;
        let mut charging = charger(rooted);
        charging.abilities[0].cooldown = 0.1;
        landed(sniper, charging)
    };
    let (walking, standing) = (shot_at(0.0), shot_at(2.0));
    assert!(standing > 1.1 * walking, "{standing:.0} of {walking:.0}");
}
