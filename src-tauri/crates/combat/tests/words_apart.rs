//! Protection that holds against some and not against others: a wall, a mist, a fight of two.

mod common;

use combat::{Aim, DamageType, Fighter, PacketEffect, StateKind};
use common::dummy::{
    all_of, caster, dummy, gunner, instant_bolt, near, packet, stretch, turret, versus,
};
use common::melee;

/// Longer than any fight.
const ALWAYS: f64 = 60.0;

/// Takes everything, with `kind` on itself all along.
fn under(kind: StateKind, within: f64) -> Fighter {
    let state = PacketEffect::State {
        kind,
        seconds: ALWAYS,
    };
    let mut fighter = caster(ALWAYS, vec![packet(state, within, Aim::Caster)]);
    fighter.stats.health = 1.0e6;
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

/// Stands right beside whoever it hits, 100 damage once a second.
fn brawler() -> Fighter {
    let mut fighter = melee(5000.0, 100.0, 1.0);
    fighter.stats.move_speed = 2000.0;
    fighter
}

fn taken(from: &Fighter, victim: &Fighter) -> f64 {
    versus(from, victim).mine[0].damage_dealt
}

#[test]
fn a_wall_stops_what_flies_and_no_blade() {
    let wall = under(StateKind::Walled, 0.0);
    assert!(taken(&turret(), &wall) < 150.0);
    let free = taken(&brawler(), &dummy());
    near(taken(&brawler(), &wall), free, 0.05 * free);
    // Of two bolts, the one that flies; the other opens where the target stands.
    let bolts = |speed: f64| {
        let mut fighter = gunner(5.0);
        fighter.stats.base_attack_damage = 0.0;
        fighter.abilities[0].projectile_speed = speed;
        fighter
    };
    // The first of the six is on its way while the wall goes up.
    assert!(taken(&bolts(1500.0), &wall) < 100.0);
    near(
        taken(&bolts(0.0), &wall),
        taken(&bolts(0.0), &dummy()),
        20.0,
    );
}

#[test]
fn a_mist_keeps_out_only_those_outside_of_it() {
    let mist = under(StateKind::Shrouded, 400.0);
    // The turret shoots from a thousand away.
    assert!(taken(&turret(), &mist) < 150.0);
    let free = taken(&brawler(), &dummy());
    near(taken(&brawler(), &mist), free, 0.05 * free);
}

#[test]
fn those_who_cannot_reach_the_shrouded_turn_to_others() {
    let team = [under(StateKind::Shrouded, 400.0), dummy()];
    let outcome = all_of(&[turret()], &team);
    near(outcome.theirs[1].damage_absorbed, 3000.0, 100.0);
}

/// Takes the first enemy apart for the whole fight, dealing nothing.
fn jailer(seconds: f64) -> Fighter {
    let alone = PacketEffect::Isolate { seconds };
    let mut fighter = caster(ALWAYS, vec![packet(alone, 0.0, Aim::Enemy)]);
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter
}

#[test]
fn two_apart_only_touch_each_other() {
    // One enemy, so that who is taken is sure; it shoots at both of mine.
    let shot = |seconds: f64| {
        let outcome = all_of(&[jailer(seconds), dummy()], &[turret()]);
        [0, 1].map(|k| outcome.mine[k].damage_absorbed)
    };
    let together = shot(0.0);
    assert!(together[1] > 500.0, "{together:?}");
    let apart = shot(ALWAYS);
    assert!(apart[1] < 100.0, "{apart:?}");
    near(apart[0], 3000.0, 100.0);
    // Nor does anyone of mine get to it.
    let helped = |seconds: f64| {
        let mine = [jailer(seconds), turret()];
        all_of(&mine, &[dummy()]).mine[1].damage_dealt
    };
    near(helped(0.0), 3000.0, 50.0);
    assert!(helped(ALWAYS) < 100.0);
    // Half of the time apart is half of it lost.
    let gone = 15.0 / stretch(3.0);
    near(helped(15.0), 100.0 * (30.0 - gone), 100.0);
}

#[test]
fn being_apart_changes_nothing_in_a_duel() {
    let fights = |seconds: f64| {
        let mut mine = jailer(seconds);
        mine.stats.base_attack_damage = 100.0;
        let outcome = versus(&mine, &turret());
        (outcome.margin, outcome.mine[0].damage_dealt)
    };
    let (with, without) = (fights(7.0), fights(0.0));
    near(with.0, without.0, 1.0e-6);
    near(with.1, without.1, 1.0e-6);
}

#[test]
fn a_shield_that_is_shattered_absorbs_nothing_more() {
    let shield = PacketEffect::Shield {
        seconds: ALWAYS,
        magic_only: false,
    };
    let mut shielded = caster(ALWAYS, vec![packet(shield, 2000.0, Aim::Caster)]);
    shielded.stats.health = 1.0e6;
    shielded.stats.base_attack_damage = 0.0;
    // It goes off five times, on whatever is left by then: the first comes with the shield.
    let absorbed = |effect: PacketEffect| {
        let mut mine = gunner(6.0);
        mine.abilities = vec![instant_bolt(0.0, 6.0)];
        mine.abilities[0].packets = vec![packet(effect, 0.0, Aim::Enemy)];
        versus(&mine, &shielded).theirs[0].damage_prevented
    };
    let whole = absorbed(PacketEffect::Damage(DamageType::True));
    near(whole, 2000.0, 1.0);
    let left = absorbed(PacketEffect::Shatter { share: 1.0 });
    assert!(left < 1000.0, "{left}");
    // One that does it in some of its uses leaves more of the shield in place.
    let some = absorbed(PacketEffect::Shatter { share: 0.25 });
    assert!(some > 1.2 * left && some < whole, "{some} between {left} and {whole}");
}
