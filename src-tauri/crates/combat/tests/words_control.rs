//! The principle behind grounding, the new states and the boosts to control resistance.

mod common;

use combat::{
    Aim, BoostStat, Control, ControlKind, DamageType, Fighter, PacketEffect, Scene, StateKind,
};
use common::dummy::{caster, dummy, near, packet, turret, versus};
use common::{body, bolt, fight, melee, ranged};

#[test]
fn a_grounded_enemy_cannot_leap_in() {
    let mut leaper = melee(3000.0, 100.0, 1.0);
    leaper.stats.move_speed = 330.0;
    let mut leap = bolt(DamageType::Physical, 100.0, 3.0, 200.0);
    leap.dash = 600.0;
    leaper.abilities = vec![leap];
    let mut kiter = ranged(2000.0, 100.0, 1.0, 600.0);
    kiter.stats.move_speed = 330.0;
    let mut hold = bolt(DamageType::True, 0.0, 2.0, 900.0);
    hold.cast_time = 0.0;
    let lasts = |ability: &combat::Ability| {
        let mut mine = kiter.clone();
        mine.abilities = vec![ability.clone()];
        let theirs = std::slice::from_ref(&leaper);
        fight(Scene::TeamFight, &[mine], theirs).time_to_die
    };
    let free = lasts(&hold);
    hold.controls = vec![Control {
        kind: ControlKind::Ground,
        seconds: 2.0,
    }];
    let grounded = lasts(&hold);
    assert!(grounded > free + 1.0, "{free} then {grounded}");
}

/// A victim that puts itself in `state` for the whole fight.
fn in_state(kind: StateKind) -> Fighter {
    let state = PacketEffect::State {
        kind,
        seconds: 30.0,
    };
    let mut fighter = caster(1000.0, vec![packet(state, 0.0, Aim::Caster)]);
    fighter.stats.health = 1.0e6;
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

#[test]
fn attacks_miss_the_evasive() {
    let taken = |victim: &Fighter| versus(&turret(), victim).mine[0].damage_dealt;
    assert!(taken(&in_state(StateKind::Evasive)) < 100.0);
    near(taken(&dummy()), 3000.0, 20.0);
}

#[test]
fn the_unseen_draw_little_attention() {
    let team = [in_state(StateKind::Invisible), dummy()];
    let outcome = fight(Scene::TeamFight, &[turret()], &team);
    let [unseen, seen] = [0, 1].map(|k| outcome.theirs[k].damage_absorbed);
    near(unseen / seen, 0.2, 0.03);
}

#[test]
fn tenacity_and_slow_resistance_gained_shorten_what_is_taken() {
    let mut binder = caster(5.0, Vec::new());
    binder.stats.health = 1.0e6;
    binder.abilities[0].controls = vec![Control {
        kind: ControlKind::Stun,
        seconds: 2.0,
    }];
    let attacks = |boost: f64| {
        let tenacity = PacketEffect::Boost {
            stat: BoostStat::Tenacity,
            seconds: 30.0,
        };
        let mut mine = caster(1000.0, vec![packet(tenacity, boost, Aim::Caster)]);
        mine.stats.health = 1.0e5;
        versus(&mine, &binder).mine[0].damage_dealt
    };
    assert!(attacks(0.6) > attacks(0.0) + 300.0);
}

#[test]
fn a_blink_away_keeps_a_chaser_off() {
    let mut chaser = melee(3000.0, 200.0, 1.0);
    chaser.stats.move_speed = 345.0;
    let mut kiter = body(2000.0);
    kiter.stats.attack_range = 550.0;
    kiter.stats.move_speed = 340.0;
    let lasts = |distance: f64| {
        let blink = packet(PacketEffect::Retreat, distance, Aim::Caster);
        let mut away = bolt(DamageType::True, 0.0, 3.0, 900.0);
        away.packets = vec![blink];
        let mut mine = kiter.clone();
        mine.abilities = vec![away];
        let theirs = std::slice::from_ref(&chaser);
        fight(Scene::TeamFight, &[mine], theirs).time_to_die
    };
    let (stuck, away) = (lasts(0.0), lasts(400.0));
    assert!(away > stuck + 0.5, "{stuck} then {away}");
}
