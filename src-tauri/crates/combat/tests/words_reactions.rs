//! More principles of triggered effects: what impairs, what aids, what limits them and whom they
//! reach.

mod common;

use combat::{
    Ability, Aim, Condition, Control, ControlKind, DamageType, Effect, Event, Fighter,
    PacketEffect, Scene, Slow,
};
use common::dummy::{
    added, caster, dealt, dummy, gunner, instant_bolt, near, packet, procs, turret, with,
};
use common::{body, fight};

/// A gunner whose bolt also does `crowd`.
fn crowding(change: impl Fn(&mut Ability)) -> Fighter {
    let mut fighter = gunner(10.0);
    change(&mut fighter.abilities[0]);
    fighter
}

#[test]
fn slowing_is_impairing_but_not_immobilizing() {
    let slowing = crowding(|a| {
        a.slows = vec![Slow {
            share: 0.5,
            seconds: 1.0,
        }];
    });
    let stunning = crowding(|a| {
        a.controls = vec![Control {
            kind: ControlKind::Stun,
            seconds: 1.0,
        }];
    });
    let added = |base: &Fighter, on| added(base.clone(), on, (50.0, 0.0), &dummy());
    near(added(&slowing, Event::Impair), 200.0, 10.0);
    near(added(&slowing, Event::Immobilize), 0.0, 1.0e-9);
    near(added(&stunning, Event::Impair), 200.0, 10.0);
    near(added(&stunning, Event::Immobilize), 200.0, 10.0);
}

#[test]
fn shielding_oneself_and_aiding_an_ally() {
    let shield = PacketEffect::Shield {
        seconds: 2.0,
        magic_only: false,
    };
    let mut selfish = caster(10.0, vec![packet(shield, 100.0, Aim::Caster)]);
    selfish.stats.health = 1.0e5;
    let mut shooter = turret();
    shooter.stats.health = 1.0e6;
    assert!(added(selfish.clone(), Event::Shielded, (100.0, 0.0), &shooter) > 200.0);
    near(
        added(selfish, Event::Support, (100.0, 0.0), &shooter),
        0.0,
        1.0e-9,
    );
    let helper = caster(
        10.0,
        vec![packet(shield, 100.0, Aim::Ally(combat::AllyPick::All))],
    );
    let total = |helper: Fighter| {
        let team = [helper, body(1000.0)];
        let theirs = std::slice::from_ref(&shooter);
        fight(Scene::TeamFight, &team, theirs).mine[0].damage_dealt
    };
    let supporting = procs(helper.clone(), Event::Support, 100.0, 0.0);
    assert!(total(supporting) - total(helper) > 200.0);
}

#[test]
fn mana_charges_and_conditions_limit_it() {
    let mut does = instant_bolt(100.0, 1000.0);
    does.charges = 3;
    let charged = |does: Ability, when| {
        let effect = Effect::Triggered {
            on: Event::Every,
            when,
            does: Box::new(does),
        };
        dealt(&with(turret(), effect)) - dealt(&turret())
    };
    near(charged(does.clone(), Vec::new()), 300.0, 10.0);
    // No mana to pay for it.
    does.mana_cost = 100.0;
    near(charged(does.clone(), Vec::new()), 0.0, 1.0e-9);
    does.mana_cost = 0.0;
    let never = vec![Condition::TargetBelow(0.5)];
    near(charged(does, never), 0.0, 1.0e-9);
}

#[test]
fn a_proc_lands_on_every_enemy_its_area_reaches() {
    let mut does = instant_bolt(100.0, 1000.0);
    does.packets = vec![packet(
        PacketEffect::Damage(DamageType::True),
        100.0,
        Aim::Around { radius: 9000.0 },
    )];
    let effect = Effect::Triggered {
        on: Event::Start,
        when: Vec::new(),
        does: Box::new(does),
    };
    let total = |mine: &Fighter| {
        let team = [dummy(), dummy(), dummy()];
        let mine = std::slice::from_ref(mine);
        fight(Scene::TeamFight, mine, &team).mine[0].damage_dealt
    };
    near(
        total(&with(turret(), effect)) - total(&turret()),
        300.0,
        10.0,
    );
}
