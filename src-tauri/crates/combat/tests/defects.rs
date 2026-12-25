//! What the review found broken, one test each.

mod common;

use combat::{
    Ability, Aim, Bonus, Counted, DamageType, Delivery, Effect, Event, Packet, PacketEffect,
    StateKind,
};
use common::dummy::{
    all_of, dealt, dummy, flat, gunner, instant_bolt, near, packet, turret, versus, with,
};
use common::{body, fight, hurt};

#[test]
fn mana_comes_back_during_the_fight() {
    // 10 mana a second and 100 a cast: one cast at the start and two more in 30 s.
    let mut mine = gunner(1.0);
    mine.stats.mana = 100.0;
    mine.stats.mana_per_5 = 50.0;
    mine.abilities[0].mana_cost = 100.0;
    let mut dry = mine.clone();
    dry.stats.mana_per_5 = 0.0;
    near(dealt(&mine) - dealt(&dry), 300.0, 20.0);
}

#[test]
fn a_spell_shield_cast_as_a_state_stops_the_next_ability() {
    let shield = PacketEffect::State {
        kind: StateKind::SpellShield,
        seconds: 10.0,
    };
    let mut wearer = dummy();
    wearer.abilities = vec![Ability {
        cooldown: 100.0,
        packets: vec![packet(shield, 0.0, Aim::Caster)],
        ..Ability::default()
    }];
    // The shield goes up as the fight starts; my first bolt comes a second later.
    let mut mine = gunner(5.0);
    mine.abilities[0].cast_time = 0.5;
    let lost =
        versus(&mine, &dummy()).mine[0].damage_dealt - versus(&mine, &wearer).mine[0].damage_dealt;
    near(lost, 100.0, 30.0);
}

#[test]
fn stacks_without_a_key_go_off_at_the_most_they_can_be() {
    let effect = Effect::Stored {
        counted: Counted::ATTACKS,
        max: 4,
        release: None,
        while_held: Vec::new(),
        first: flat(100.0),
        each: flat(20.0),
        at_max: Bonus::default(),
    };
    // 30 attacks: seven discharges of 160, and the eighth half filled.
    near(dealt(&with(turret(), effect)) - 3000.0, 7.0 * 160.0, 100.0);
}

#[test]
fn an_auras_damage_reduction_protects_the_allies() {
    let aura = Effect::Aura {
        radius: 0.0,
        each: Bonus {
            damage_reduction: 0.25,
            ..Bonus::default()
        },
    };
    let taken = |giver| {
        let team = [giver, body(1.0e6)];
        let outcome = fight(combat::Scene::TeamFight, &[turret()], &team);
        outcome.theirs[1].damage_absorbed
    };
    let (bare, covered) = (taken(body(1.0e6)), taken(with(body(1.0e6), aura)));
    near(covered, 0.75 * bare, 0.02 * bare);
}

#[test]
fn damage_over_time_only_hurts_whom_it_landed_on() {
    let burn = Packet {
        delivery: Delivery::OverTime { seconds: 10.0 },
        ..hurt(DamageType::True, 1000.0)
    };
    // One cast, when the walker first comes within 500.
    let mut mine = body(1.0e6);
    mine.stats.move_speed = 0.0;
    mine.abilities = vec![Ability {
        cooldown: 1.0e5,
        range: 500.0,
        packets: vec![burn],
        ..Ability::default()
    }];
    let walker = body(1.0e6);
    // It cannot be touched until long after the cast.
    let hidden = PacketEffect::State {
        kind: StateKind::Untargetable,
        seconds: 6.0,
    };
    let mut shy = body(1.0e6);
    shy.effects = vec![Effect::Triggered {
        on: Event::Start,
        when: Vec::new(),
        does: Box::new(Ability {
            cooldown: 1.0e5,
            packets: vec![packet(hidden, 0.0, Aim::Caster)],
            ..Ability::default()
        }),
    }];
    let outcome = all_of(&[mine], &[walker, shy]);
    near(outcome.theirs[0].damage_absorbed, 1000.0, 1.0);
    near(outcome.theirs[1].damage_absorbed, 0.0, 1.0);
}

#[test]
fn damage_over_time_follows_who_walks_away() {
    let burn = Packet {
        delivery: Delivery::OverTime { seconds: 10.0 },
        ..hurt(DamageType::True, 1000.0)
    };
    let mut bolt = instant_bolt(0.0, 1.0e5);
    bolt.packets = vec![burn];
    let mut mine = body(1.0e6);
    mine.abilities = vec![bolt];
    let mut runner = body(1.0e6);
    runner.stats.attack_range = 5000.0;
    near(dealt_on(&mine, &runner), 1000.0, 1.0);
}

fn dealt_on(mine: &combat::Fighter, theirs: &combat::Fighter) -> f64 {
    versus(mine, theirs).mine[0].damage_dealt
}
