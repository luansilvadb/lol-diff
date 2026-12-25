//! The ways an ability can land: several casts, streams of shots, on hit, over time.

mod common;

use combat::{Channel, Control, ControlKind, DamageType, Delivery, Effect, Formula, Recast, Slow};
use common::dummy::{dealt, dummy, gunner, instant_bolt, near, turret, versus, with};
use common::hurt;

#[test]
fn further_casts_of_the_same_key_land_too() {
    let mut mine = gunner(5.0);
    mine.abilities[0].recast = Some(Recast {
        times: 2,
        packets: vec![hurt(DamageType::True, 100.0)],
    });
    near(dealt(&mine) - dealt(&gunner(5.0)), 1400.0, 80.0);
}

#[test]
fn stored_charges_are_spent_at_the_start() {
    let mut mine = gunner(30.0);
    let one = dealt(&mine);
    mine.abilities[0].charges = 3;
    near(dealt(&mine) - one, 200.0, 40.0);
}

#[test]
fn a_channel_fires_its_shots_and_may_replace_attacks() {
    let channelled = |replaces_attacks| {
        let mut mine = gunner(10.0);
        mine.abilities[0].packets = vec![hurt(DamageType::True, 10.0)];
        mine.abilities[0].channel = Some(Channel {
            seconds: 3.0,
            per_second: 4.0,
            on_hit: 0.0,
            replaces_attacks,
        });
        dealt(&mine)
    };
    // Twelve shots of 10 for each of 4 casts, the last one cut by the end.
    let beside = channelled(false) - 3000.0;
    assert!((360.0..=480.0).contains(&beside), "{beside}");
    let instead = channelled(true);
    assert!(instead < 3000.0 - 600.0, "{instead}");
}

#[test]
fn abilities_apply_their_share_of_on_hit_effects() {
    let on_hit = Effect::OnHit {
        kind: DamageType::True,
        damage: Formula::flat(50.0),
    };
    let mut mine = with(gunner(5.0), on_hit);
    let without = dealt(&mine);
    mine.abilities[0].on_hit = 0.5;
    near(dealt(&mine) - without, 7.0 * 25.0, 5.0);
}

#[test]
fn an_attack_reset_buys_one_more_attack() {
    let mut mine = gunner(5.0);
    let without = dealt(&mine);
    mine.abilities[0].resets_attack = true;
    let gained = dealt(&mine) - without;
    assert!((200.0..=750.0).contains(&gained), "{gained}");
}

#[test]
fn damage_can_ride_the_next_attacks_or_spread_over_time() {
    let with_delivery = |delivery| {
        let mut mine = gunner(5.0);
        mine.abilities[0].packets[0].delivery = delivery;
        dealt(&mine) - 3000.0
    };
    near(
        with_delivery(Delivery::NextAttacks { attacks: 2.0 }),
        1400.0,
        150.0,
    );
    near(
        with_delivery(Delivery::OverTime { seconds: 2.0 }),
        700.0,
        120.0,
    );
}

#[test]
fn every_control_and_slow_of_an_ability_counts() {
    let held = |controls: Vec<Control>, slows: Vec<Slow>| {
        let mut mine = turret();
        let mut ability = instant_bolt(0.0, 10.0);
        ability.controls = controls;
        ability.slows = slows;
        mine.abilities = vec![ability];
        versus(&mine, &dummy()).mine[0].control_seconds
    };
    let stun = Control {
        kind: ControlKind::Stun,
        seconds: 1.0,
    };
    let root = Control {
        kind: ControlKind::Root,
        seconds: 1.0,
    };
    let slow = Slow {
        share: 0.5,
        seconds: 2.0,
    };
    let one = held(vec![stun], Vec::new());
    near(one, 4.0, 0.5);
    assert!(held(vec![stun, root], Vec::new()) >= one);
    // Slows are not holds: they show up in how late a walking enemy arrives.
    near(held(vec![stun], vec![slow]), one, 1.0e-6);
}

#[test]
fn a_slow_keeps_a_walking_enemy_away_longer() {
    let arrives = |slows| {
        let mut mine = turret();
        mine.abilities = vec![instant_bolt(0.0, 2.0)];
        mine.abilities[0].slows = slows;
        let enemy = common::melee(2000.0, 100.0, 1.0);
        versus(&mine, &enemy).time_to_die
    };
    let slow = Slow {
        share: 0.6,
        seconds: 2.0,
    };
    let (free, slowed) = (arrives(Vec::new()), arrives(vec![slow]));
    assert!(slowed > free + 0.3, "{free} -> {slowed}");
}
