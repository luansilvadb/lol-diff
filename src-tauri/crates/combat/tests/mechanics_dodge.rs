//! Skill shots can be walked out of: how much lands, against sums done by hand.

mod common;

use combat::{Ability, DamageType, Fighter};
use common::body;
use common::dummy::{all_of, near};

/// One use of 100 true damage in the whole fight, half a second after the target sees it coming.
fn sniper(change: impl Fn(&mut Ability)) -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.stats.attack_range = 1000.0;
    let mut ability = common::bolt(DamageType::True, 100.0, 1.0e6, 1000.0);
    ability.cast_time = 0.5;
    ability.aimed = true;
    ability.width = 120.0;
    change(&mut ability);
    fighter.abilities = vec![ability];
    fighter
}

/// Someone who walks this fast.
fn walker(speed: f64) -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.stats.attack_range = 1000.0;
    fighter.stats.move_speed = speed;
    fighter
}

fn landed(mine: Fighter, target: Fighter) -> f64 {
    all_of(&[mine], &[target]).mine[0].damage_dealt
}

/// What lands on someone who walks this fast: half a second of it, seven tenths of it well spent,
/// out of 120 of width and 65 of body.
fn by_hand(speed: f64) -> f64 {
    let walked = combat::Tuning::default().dodging * speed * 0.5;
    100.0 / (1.0 + (walked / 185.0).powi(2))
}

#[test]
fn what_lands_is_the_warning_against_the_width() {
    near(landed(sniper(|_| ()), walker(340.0)), by_hand(340.0), 0.01);
    // Nobody walks slower than 110.
    near(landed(sniper(|_| ()), walker(0.0)), by_hand(110.0), 0.01);
    near(
        landed(sniper(|a| a.aimed = false), walker(340.0)),
        100.0,
        0.01,
    );
}

#[test]
fn a_wider_a_faster_or_a_nearer_one_lands_more() {
    let at = |change: fn(&mut Ability)| landed(sniper(change), walker(340.0));
    let usual = at(|a| a.projectile_speed = 1200.0);
    assert!(at(|a| (a.projectile_speed, a.width) = (1200.0, 300.0)) > usual + 5.0);
    assert!(at(|a| a.projectile_speed = 3000.0) > usual + 5.0);
    // Unknown width is taken for a usual one, not for none.
    let unknown = at(|a| (a.projectile_speed, a.width) = (1200.0, 0.0));
    near(unknown, usual, 0.01);
    let mut near_one = sniper(|a| a.projectile_speed = 1200.0);
    near_one.stats.attack_range = 150.0;
    near_one.abilities[0].range = 200.0;
    let mut close = walker(340.0);
    close.stats.attack_range = 150.0;
    assert!(landed(near_one, close) > usual + 5.0);
}

#[test]
fn its_control_misses_with_it_and_its_cost_is_paid_all_the_same() {
    let stunning = |aimed| {
        sniper(move |a| {
            a.aimed = aimed;
            a.controls = vec![combat::Control {
                kind: combat::ControlKind::Root,
                seconds: 1.0,
            }];
        })
    };
    // The part of a use that lands first must not hold the target for the rest of it.
    let held = |aimed| all_of(&[stunning(aimed)], &[walker(340.0)]).mine[0].control_seconds;
    near(held(false), 1.0, 0.01);
    near(held(true), by_hand(340.0) / 100.0, 0.01);
    // Two uses' worth of mana buys two uses, however much of them lands.
    let uses = |speed| {
        let mut mine = sniper(|a| (a.cooldown, a.mana_cost) = (2.0, 50.0));
        mine.stats.mana = 100.0;
        landed(mine, walker(speed))
    };
    near(uses(0.0), 2.0 * by_hand(110.0), 0.01);
    near(uses(340.0), 2.0 * by_hand(340.0), 0.01);
}
