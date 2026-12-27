//! Synthetic fighters for the tests: no champion, item or rune names anywhere.

#![allow(dead_code)] // Each test file uses its own subset.

pub mod by_hand;
pub mod cases;
pub mod counting;
pub mod coverage;
pub mod criteria;
pub mod deeds;
pub mod dummy;
pub mod effects;
pub mod hostile;
pub mod hostile_effects;
pub mod hostile_fighter;
pub mod hostile_kit;
mod hostile_rules;
pub mod hostile_when;
pub mod lasting;
pub mod nudges;
pub mod only;
pub mod profiles;
pub mod raises;
pub mod random;
pub mod rng;

use combat::{
    simulate, Ability, Aim, DamageType, Delivery, Fighter, Formula, Outcome, Packet, PacketEffect,
    Scene, Stats,
};

pub use nudges::Purchase;

/// A melee body with nothing but health.
pub fn body(health: f64) -> Fighter {
    Fighter {
        stats: Stats {
            health,
            move_speed: 340.0,
            ..Stats::default()
        },
        level: 1,
        ..Fighter::default()
    }
}

pub fn melee(health: f64, ad: f64, attack_speed: f64) -> Fighter {
    let mut fighter = body(health);
    fighter.stats.base_attack_damage = ad;
    fighter.stats.attack_speed = attack_speed;
    fighter
}

pub fn ranged(health: f64, ad: f64, attack_speed: f64, range: f64) -> Fighter {
    let mut fighter = melee(health, ad, attack_speed);
    fighter.stats.attack_range = range;
    fighter
}

/// Damage on one enemy, ready at the start and every `cooldown` seconds.
pub fn bolt(kind: DamageType, damage: f64, cooldown: f64, range: f64) -> Ability {
    Ability {
        cooldown,
        range,
        cast_time: 0.25,
        packets: vec![hurt(kind, damage)],
        ..Ability::default()
    }
}

pub fn hurt(kind: DamageType, damage: f64) -> Packet {
    Packet {
        effect: PacketEffect::Damage(kind),
        amount: Formula::flat(damage),
        delivery: Delivery::Instant,
        aim: Aim::Enemy,
        crit: false,
    }
}

/// A ranged fighter whose damage is all one magic bolt: a burst, then a long wait.
pub fn burst(health: f64, damage: f64) -> Fighter {
    let mut fighter = body(health);
    fighter.stats.attack_range = 550.0;
    fighter.abilities = vec![bolt(DamageType::Magic, damage, 12.0, 600.0)];
    fighter
}

pub fn fight(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> Outcome {
    match simulate(scene, mine, theirs) {
        Ok(outcome) => outcome,
        Err(error) => panic!("{error}"),
    }
}

pub fn margin(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
    fight(scene, mine, theirs).margin
}

/// How much the margin grows when `buff` is given to the first fighter of `mine`.
pub fn gain(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
    buff: impl Fn(&mut Fighter),
) -> f64 {
    let mut bought = mine.to_vec();
    buff(&mut bought[0]);
    margin(scene, &bought, theirs) - margin(scene, mine, theirs)
}
