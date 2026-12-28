//! A target that only takes it, so that the whole 30 seconds of a fight add up to a sum that can be
//! done by hand: everyone is in reach from the start and nobody falls.

use combat::{
    simulate_tuned, Ability, Aim, DamageType, Delivery, Effect, Event, Fighter, Formula, Growth,
    Outcome, Packet, PacketEffect, Scene, Strike, Tuning,
};

use super::{body, bolt, ranged};

/// Seconds a fight lasts when nobody falls.
pub const FIGHT: f64 = 30.0;

pub fn dummy() -> Fighter {
    let mut fighter = body(1.0e6);
    // It holds everyone "under fire" from the start, so protective casts are not held back.
    fighter.stats.attack_range = 5000.0;
    fighter
}

/// 100 attack damage once a second, from anywhere.
pub fn turret() -> Fighter {
    ranged(5000.0, 100.0, 1.0, 1000.0)
}

/// A turret with one bolt of 100 true damage every `cooldown` seconds, cast in no time: one use
/// at once, then one per cooldown.
pub fn gunner(cooldown: f64) -> Fighter {
    let mut fighter = turret();
    fighter.abilities = vec![instant_bolt(100.0, cooldown)];
    fighter
}

pub fn instant_bolt(damage: f64, cooldown: f64) -> Ability {
    let mut ability = bolt(DamageType::True, damage, cooldown, 1000.0);
    ability.cast_time = 0.0;
    ability
}

/// A cost that doubles and grows by 100 with each use.
pub fn dearer() -> Option<Growth> {
    Some(Growth {
        factor: 2.0,
        step: 100.0,
        most: 4.0,
        lasts: 60.0,
        ceiling: 0.0,
    })
}

pub fn flat(damage: f64) -> Vec<Strike> {
    vec![Strike::new(DamageType::True, Formula::flat(damage))]
}

pub fn with(mut fighter: Fighter, effect: Effect) -> Fighter {
    fighter.effects.push(effect);
    fighter
}

/// A fight sure to go on to the end, which nobody leaves: every second counts in full.
pub fn endless() -> Tuning {
    Tuning {
        fight_seconds: f64::INFINITY,
        trade_seconds: f64::INFINITY,
        escape: 0.0,
        between_fights: f64::INFINITY,
        ..Tuning::default()
    }
}

/// Seconds that go by for each one spent fighting, with so many people there.
pub fn stretch(people: f64) -> f64 {
    (people / 2.0).powf(0.7)
}

/// Of the enemies past the first that an area could get, the share there to be hit.
pub fn crowd(people: f64) -> f64 {
    Tuning::default().bunched / stretch(people)
}

pub fn versus(mine: &Fighter, theirs: &Fighter) -> Outcome {
    all_of(std::slice::from_ref(mine), std::slice::from_ref(theirs))
}

/// `versus` for whole teams.
pub fn all_of(mine: &[Fighter], theirs: &[Fighter]) -> Outcome {
    match simulate_tuned(Scene::TeamFight, mine, theirs, &endless()) {
        Ok(outcome) => outcome,
        Err(error) => panic!("{error}"),
    }
}

/// Damage `mine` does to a dummy in a whole fight.
pub fn dealt(mine: &Fighter) -> f64 {
    versus(mine, &dummy()).mine[0].damage_dealt
}

#[track_caller]
pub fn near(found: f64, by_hand: f64, tolerance: f64) {
    assert!(
        (found - by_hand).abs() <= tolerance,
        "by hand {by_hand:.1}, simulated {found:.1}"
    );
}

/// A gunner whose ability does `packets` instead of its bolt.
pub fn caster(cooldown: f64, packets: Vec<Packet>) -> Fighter {
    let mut fighter = gunner(cooldown);
    fighter.abilities[0].packets = packets;
    fighter
}

pub fn packet(effect: PacketEffect, amount: f64, aim: Aim) -> Packet {
    Packet {
        effect,
        amount: Formula::flat(amount),
        delivery: Delivery::Instant,
        aim,
        crit: false,
    }
}

/// `fighter` with `damage` of true damage that goes off `on` the event.
pub fn procs(fighter: Fighter, on: Event, damage: f64, cooldown: f64) -> Fighter {
    let mut does = instant_bolt(damage, cooldown);
    does.cooldown = cooldown;
    with(
        fighter,
        Effect::Triggered {
            on,
            when: Vec::new(),
            does: Box::new(does),
        },
    )
}

/// What the procs add to the damage `base` does to `target`.
pub fn added(base: Fighter, on: Event, (damage, cooldown): (f64, f64), target: &Fighter) -> f64 {
    let plain = versus(&base, target).mine[0].damage_dealt;
    versus(&procs(base, on, damage, cooldown), target).mine[0].damage_dealt - plain
}
