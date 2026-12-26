//! What counts hits: every n-th on the same enemy, stacks that run out and guards against the next
//! few. A turret attacks once a second for 100, 30 times in a fight.

mod common;

use combat::{
    Aim, Bonus, Condition, Counted, DamageType, Effect, Event, Hitters, PacketEffect, Stacks,
};
use common::dummy::{added, caster, dealt, dummy, gunner, near, packet, turret, with};
use common::{body, hurt};

fn nth(counted: Counted, every: u8, within: f64, rest: f64) -> Event {
    Event::Nth {
        counted,
        by: Hitters::Holder,
        every,
        within,
        rest,
    }
}

#[test]
fn the_third_hit_goes_off_and_not_before() {
    let third = nth(Counted::ATTACKS, 3, 0.0, 0.0);
    near(added(turret(), third, (100.0, 0.0), &dummy()), 1000.0, 40.0);
    // With a long cooldown, once; with one of 10 s, the hits of the next one only count after it.
    near(
        added(turret(), third, (100.0, 1000.0), &dummy()),
        100.0,
        8.0,
    );
    let every_thirteen = added(turret(), third, (100.0, 10.0), &dummy());
    assert!(
        (200.0..=300.0).contains(&every_thirteen),
        "{every_thirteen:.0}"
    );
}

#[test]
fn hits_too_far_apart_are_forgotten() {
    let slow = |within| {
        let mut fighter = turret();
        fighter.stats.attack_speed = 0.4;
        added(
            fighter,
            nth(Counted::ATTACKS, 3, within, 0.0),
            (100.0, 0.0),
            &dummy(),
        )
    };
    // An attack every 2.5 s: three of them take 5 s and never come within 2.
    near(slow(2.0), 0.0, 1.0e-9);
    assert!(slow(12.0) > 250.0, "{:.0}", slow(12.0));
}

#[test]
fn nothing_counts_while_it_rests() {
    let resting = added(
        turret(),
        nth(Counted::ATTACKS, 3, 0.0, 7.0),
        (100.0, 0.0),
        &dummy(),
    );
    // Three attacks and then 7 s of nothing: every ten.
    assert!((250.0..=400.0).contains(&resting), "{resting:.0}");
}

#[test]
fn damage_has_to_come_within_its_time() {
    // 100 a second: 500 take 5 s.
    let burst = |within| {
        let on = Event::HealthDealt {
            share: 0.01,
            within,
        };
        added(turret(), on, (100.0, 0.0), &body(5.0e4))
    };
    near(burst(3.0), 0.0, 1.0e-9);
    assert!(burst(12.0) > 400.0, "{:.0}", burst(12.0));
    let hit = |damage| {
        let on = Event::HurtBy {
            damage,
            within: 2.0,
        };
        let mut tough = turret();
        tough.stats.health = 1.0e5;
        added(tough.clone(), on, (100.0, 0.0), &tough)
    };
    near(hit(1000.0), 0.0, 1.0e-9);
    assert!(hit(100.0) > 2000.0, "{:.0}", hit(100.0));
}

fn stacks(change: impl Fn(&mut Stacks)) -> Effect {
    let mut stacks = Stacks {
        max: 4.0,
        ..Stacks::default()
    };
    change(&mut stacks);
    Effect::Stacks(stacks)
}

/// Twice the damage of a turret.
fn twice() -> Bonus {
    Bonus {
        attack_damage: 100.0,
        ..Bonus::default()
    }
}

#[test]
fn a_full_load_gives_what_only_it_gives() {
    let full = with(
        turret(),
        stacks(|s| (s.per_attack, s.at_max) = (1.0, twice())),
    );
    // Full after 4 attacks, and every one of the others does 100 more.
    near(dealt(&full), 5600.0, 120.0);
    let none = with(
        turret(),
        stacks(|s| (s.per_attack, s.max, s.at_max) = (1.0, 40.0, twice())),
    );
    near(dealt(&none), 3000.0, 1.0);
}

#[test]
fn stacks_go_when_nothing_adds_to_them() {
    let lasting = |seconds| {
        let mut fighter = turret();
        fighter.stats.attack_speed = 0.25;
        let effect = stacks(|s| (s.per_attack, s.seconds, s.each) = (1.0, seconds, twice()));
        dealt(&with(fighter, effect))
    };
    // An attack every 4 s keeps what lasts 9 and loses what lasts 2.
    let (kept, lost, forever) = (lasting(9.0), lasting(2.0), lasting(0.0));
    near(kept, forever, 0.05 * forever);
    assert!(lost < 0.7 * kept, "{lost:.0} against {kept:.0}");
}

#[test]
fn only_an_ability_that_hits_counts_as_a_hit() {
    let gained = |on: Aim| {
        let mut fighter = gunner(5.0);
        fighter.abilities[0].packets =
            vec![packet(PacketEffect::Damage(DamageType::True), 100.0, on)];
        fighter.stats.health = 1.0e6;
        let effect = stacks(|s| (s.per_hit, s.each) = (1.0, twice()));
        dealt(&with(fighter.clone(), effect)) - dealt(&fighter)
    };
    // Four bolts fill it, at 0, 5, 10 and 15 s: 100, 200 and 300 for five attacks each, then 400.
    near(gained(Aim::Enemy), 500.0 + 1000.0 + 1500.0 + 6000.0, 700.0);
    near(gained(Aim::Caster), 0.0, 1.0e-9);
}

#[test]
fn one_wait_for_two_that_share_it() {
    let each = |group: Option<u32>| {
        let mut fighter = turret();
        for _ in 0..2 {
            let mut does = common::dummy::instant_bolt(100.0, 10.0);
            does.waits_with = group;
            fighter.effects.push(Effect::Triggered {
                on: Event::Every,
                when: vec![Condition::Always],
                does: Box::new(does),
            });
        }
        dealt(&fighter) - 3000.0
    };
    near(each(None), 600.0, 5.0);
    let shared = each(Some(1));
    assert!((280.0..=420.0).contains(&shared), "{shared:.0}");
}

#[test]
fn a_shield_sets_it_off_once() {
    let shield = PacketEffect::Shield {
        seconds: 10.0,
        magic_only: false,
    };
    let shielding = caster(1000.0, vec![packet(shield, 5000.0, Aim::Caster)]);
    // It holds for ten seconds, and was gained once.
    near(
        added(shielding, Event::Shielded, (100.0, 0.0), &dummy()),
        100.0,
        2.0,
    );
    let hitting = caster(10.0, vec![hurt(DamageType::True, 100.0)]);
    near(
        added(hitting, Event::Shielded, (100.0, 0.0), &dummy()),
        0.0,
        1.0e-9,
    );
}
