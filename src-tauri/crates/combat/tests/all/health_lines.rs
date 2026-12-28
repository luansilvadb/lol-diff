//! What waits for a health line meets the blow that takes health under it, as a lifeline's shield
//! does: it saves from a blow that would have killed. Health it grants is filled in once.

use combat::{Ability, Aim, BoostStat, DamageType, Effect, Event, Fighter, PacketEffect};

use super::common::body;
use super::common::dummy::{caster, near, packet, turret, versus, with};

/// A body of `health` that gets `does` of `size` under 30% of it.
fn saved(health: f64, does: PacketEffect, size: f64) -> Fighter {
    let packets = vec![packet(does, size, Aim::Caster)];
    let does = Box::new(Ability { cooldown: 90.0, packets, ..Ability::default() });
    let on = Event::HealthBelow(0.3);
    with(body(health), Effect::Triggered { on, when: Vec::new(), does })
}

/// Seconds it takes to kill it with one blow of `damage`, which comes out over a second.
fn falls(damage: f64, victim: Fighter) -> f64 {
    let blow = packet(PacketEffect::Damage(DamageType::True), damage, Aim::Enemy);
    let mut hitter = caster(1000.0, vec![blow]);
    hitter.stats.base_attack_damage = 0.0;
    versus(&hitter, &victim).time_to_kill
}

/// Health its bonus is worth, worn down at `pace` a second.
fn gained(health: f64, more: f64, pace: f64) -> f64 {
    let mut hitter = turret();
    hitter.stats.base_attack_damage = pace;
    let grows = PacketEffect::Boost { stat: BoostStat::Health, seconds: 5.0 };
    versus(&hitter, &saved(health, grows, more)).time_to_kill * pace - health
}

#[test]
fn health_gained_under_a_line_stands_against_the_blow_that_crosses_it() {
    let grows = PacketEffect::Boost { stat: BoostStat::Health, seconds: 5.0 };
    assert!(falls(1200.0, body(1000.0)) < 2.0);
    assert!(falls(1200.0, saved(1000.0, grows, 500.0)) > 10.0);
    // More than all of it, the new health too.
    assert!(falls(1600.0, saved(1000.0, grows, 500.0)) < 2.0);
}

/// Worn down, the line is crossed a little at a time, and each time only a part of the bonus goes off.
#[test]
fn health_gained_under_a_line_is_filled_in_once() {
    for (health, more, pace) in [
        (1000.0, 200.0, 100.0),
        (2500.0, 300.0, 250.0),
        (3000.0, 300.0, 150.0),
        (1000.0, 500.0, 100.0),
    ] {
        near(gained(health, more, pace), more, 1.0);
    }
}

#[test]
fn a_shield_set_off_under_a_line_stands_against_that_blow_too() {
    let shield = PacketEffect::Shield { seconds: 5.0, magic_only: false };
    assert!(falls(1200.0, saved(1000.0, shield, 500.0)) > 10.0);
}
