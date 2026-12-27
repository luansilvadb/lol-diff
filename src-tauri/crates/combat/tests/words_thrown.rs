//! Where a push or a pull leaves people, whoever threw them.

mod common;

use combat::{Aim, Fighter, PacketEffect};
use common::dummy::{all_of, caster, dummy, near, packet, versus};
use common::{body, melee};

/// Moves its target `length` units every four seconds, dealing nothing.
fn mover(way: PacketEffect, length: f64) -> Fighter {
    let mut fighter = caster(4.0, vec![packet(way, length, Aim::Enemy)]);
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter
}

#[test]
fn a_push_keeps_a_chaser_off_the_whole_team() {
    let mut chaser = melee(1.0e6, 100.0, 1.0);
    chaser.stats.move_speed = 345.0;
    let taken = |length: f64| {
        let mut shooter = dummy();
        shooter.stats.attack_range = 550.0;
        let team = [mover(PacketEffect::Push, length), shooter];
        all_of(&team, std::slice::from_ref(&chaser)).theirs[0].damage_dealt
    };
    let (left, pushed) = (taken(0.0), taken(400.0));
    assert!(pushed < left - 100.0, "{left} then {pushed}");
}

#[test]
fn a_pull_brings_the_enemy_to_those_who_cannot_reach_it() {
    // Someone who keeps away from a brawler that is no faster.
    let mut kiter = body(1.0e6);
    kiter.stats.attack_range = 600.0;
    kiter.stats.move_speed = 345.0;
    let dealt = |length: f64| {
        let mut brawler = melee(1.0e6, 100.0, 1.0);
        brawler.stats.move_speed = 345.0;
        let team = [mover(PacketEffect::Pull, length), brawler];
        all_of(&team, std::slice::from_ref(&kiter)).mine[1].damage_dealt
    };
    let (far, pulled) = (dealt(0.0), dealt(900.0));
    assert!(pulled > far + 100.0, "{far} then {pulled}");
}

#[test]
fn nobody_pushes_away_whom_it_wants_near() {
    let dealt = |length: f64| {
        let mut brawler = mover(PacketEffect::Push, length);
        brawler.stats.attack_range = 125.0;
        brawler.stats.move_speed = 345.0;
        brawler.stats.base_attack_damage = 100.0;
        versus(&brawler, &body(1.0e6)).mine[0].damage_dealt
    };
    near(dealt(400.0), dealt(0.0), 5.0);
}

#[test]
fn the_unstoppable_are_neither_pulled_nor_pushed() {
    let mut chaser = melee(1.0e6, 100.0, 1.0);
    chaser.stats.move_speed = 345.0;
    let free = PacketEffect::State {
        kind: combat::StateKind::CcImmune,
        seconds: 60.0,
    };
    chaser.abilities = caster(60.0, vec![packet(free, 0.0, Aim::Caster)]).abilities;
    let taken = |length: f64| {
        let mut shooter = mover(PacketEffect::Push, length);
        shooter.stats.attack_range = 550.0;
        versus(&shooter, &chaser).theirs[0].damage_dealt
    };
    near(taken(400.0), taken(0.0), 60.0);
}
