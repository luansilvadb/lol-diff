//! Attacks that are replaced, reloaded, thrown, or made by something else.

mod common;

use combat::{Counted, Effect, Strike};
use common::dummy::{dealt, flat, gunner, near, turret, with};

#[test]
fn a_magazine_reloads_and_its_last_shot_deals_more() {
    let magazine = Effect::Magazine {
        shots: 4,
        reload_seconds: 2.0,
        last: flat(50.0),
    };
    // Four shots in 4 s plus 2 s of reload: 20 shots in 30 s, 5 of them last ones.
    near(dealt(&with(turret(), magazine)), 2000.0 + 250.0, 1.0e-6);
}

#[test]
fn attacks_can_be_replaced_whole() {
    let effect = Effect::AttackIs { hits: flat(70.0) };
    near(dealt(&with(turret(), effect)), 30.0 * 70.0, 1.0e-6);
}

#[test]
fn units_beside_or_in_place_of_the_holder_attack() {
    let proxy = |replaces_attacks| Effect::Proxy {
        ability: None,
        max: 2,
        seconds: 1.0,
        hits: flat(10.0),
        replaces_attacks,
        interval: 0.0,
        on_hit: 0.0,
    };
    // Two units at one attack a second for 10.
    near(dealt(&with(turret(), proxy(false))), 3000.0 + 600.0, 1.0e-6);
    near(dealt(&with(turret(), proxy(true))), 600.0, 1.0e-6);
}

#[test]
fn units_come_with_each_cast_up_to_their_number() {
    let proxy = |max| Effect::Proxy {
        ability: Some(0),
        max,
        seconds: 1000.0,
        hits: flat(10.0),
        replaces_attacks: false,
        interval: 0.0,
        on_hit: 0.0,
    };
    let extra = |max| dealt(&with(gunner(5.0), proxy(max))) - dealt(&gunner(5.0));
    // One unit from the first cast on, then up to three of them.
    near(extra(1), 300.0, 15.0);
    assert!((600.0..=850.0).contains(&extra(3)), "{}", extra(3));
}

#[test]
fn a_thrown_weapon_empowers_one_attack_per_flight() {
    let effect = Effect::Armed {
        ability: 0,
        held: 1,
        flight_seconds: 2.0,
        hits: flat(50.0),
    };
    // Armed by the first cast, then back every 2 s: 15 empowered attacks.
    let extra = dealt(&with(gunner(5.0), effect)) - dealt(&gunner(5.0));
    near(extra, 750.0, 40.0);
}

#[test]
fn an_echo_repeats_the_copied_casts() {
    let effect = Effect::Echo {
        ability: 0,
        copied: Counted::ability(0).abilities,
        seconds: 100.0,
        hits: flat(30.0),
    };
    let extra = dealt(&with(gunner(5.0), effect)) - dealt(&gunner(5.0));
    near(extra, 6.0 * 30.0, 1.0);
}

#[test]
fn an_ability_off_cooldown_empowers_attacks() {
    let ready = Effect::WhileReady {
        ability: 0,
        hits: flat(50.0),
    };
    // A bolt the caster can never pay for stays ready: every attack carries the extra.
    let mut saving = gunner(5.0);
    saving.abilities[0].mana_cost = 100.0;
    near(dealt(&with(saving, ready.clone())), 30.0 * 150.0, 1.0e-6);
    // One that is cast at every chance leaves little room for it.
    let spent = dealt(&with(gunner(5.0), ready)) - dealt(&gunner(5.0));
    assert!(spent < 400.0, "{spent}");
}

#[test]
fn a_cast_can_give_another_ability_back() {
    let mut mine = gunner(5.0);
    mine.abilities
        .push(common::dummy::instant_bolt(500.0, 30.0));
    let without = dealt(&mine);
    let with_reset = dealt(&with(mine, Effect::Reset { by: 0, reset: 1 }));
    // Two uses of the big bolt become about one per cast of the small one.
    assert!(with_reset > without + 2000.0, "{without} -> {with_reset}");
}

#[test]
fn units_strike_at_their_own_pace_and_carry_part_of_the_on_hit() {
    let proxy = |interval, on_hit| Effect::Proxy {
        ability: None,
        max: 2,
        seconds: 1.0,
        hits: flat(10.0),
        replaces_attacks: false,
        interval,
        on_hit,
    };
    // Two units, each hitting for 10 every half second.
    let quick = dealt(&with(turret(), proxy(0.5, 0.0)));
    near(quick, 3000.0 + 1200.0, 1.0e-6);
    // One attack a second carries 20 more; each of the units' two carries half of that.
    let poison = Effect::OnHit(Strike::new(
        combat::DamageType::True,
        combat::Formula::flat(20.0),
    ));
    let carrying = with(with(turret(), poison), proxy(0.0, 0.5));
    near(dealt(&carrying), 3000.0 + 600.0 + 600.0 + 600.0, 1.0e-6);
}
