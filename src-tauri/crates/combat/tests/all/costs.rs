//! What a key costs when that is not the same from one use to the next, and mana that takes its time
//! to come back. A gunner does 100 a second with its attacks and one bolt of 100 at once and then
//! every two seconds: what the bolts add is how often it was paid for.

use combat::{Ability, Aim, Counted, Delivery, Effect, Event, Fighter, Growth, PacketEffect, Shape};
use crate::common::dummy::{all_of, dealt, dummy, gunner, near, packet, turret, with};

fn holding(mana: f64, key: impl Fn(&mut Ability)) -> Fighter {
    let mut fighter = gunner(2.0);
    fighter.stats.mana = mana;
    fighter.current_mana = Some(mana);
    key(&mut fighter.abilities[0]);
    fighter
}

/// The damage of the bolts alone.
fn bolts(fighter: &Fighter) -> f64 {
    dealt(fighter) - dealt(&turret())
}

fn dearer(factor: f64, step: f64, most: f64, lasts: f64) -> Growth {
    Growth {
        factor,
        step,
        most,
        lasts,
        ceiling: 0.0,
    }
}

#[test]
fn each_use_made_soon_after_the_last_costs_more() {
    let cost = |growth: Option<Growth>, mana: f64| {
        bolts(&holding(mana, |key| {
            key.mana_cost = 100.0;
            key.growth = growth;
        }))
    };
    // Seven at the same price; at 100, 200 and 300 there are three, and a quarter of the fourth.
    near(cost(None, 700.0), 700.0, 10.0);
    near(
        cost(Some(dearer(1.0, 100.0, 20.0, 60.0)), 700.0),
        325.0,
        10.0,
    );
    // Left alone for longer than it lasts, it is back to the first price.
    near(
        cost(Some(dearer(1.0, 100.0, 20.0, 1.0)), 700.0),
        700.0,
        10.0,
    );
    // Doubled, and no further than twice over: 100, 200, 400 and 400.
    near(cost(Some(dearer(2.0, 0.0, 2.0, 60.0)), 1100.0), 400.0, 10.0);
}

#[test]
fn no_use_is_made_that_takes_too_much() {
    let limited = holding(10_000.0, |key| {
        key.mana_cost = 100.0;
        key.growth = Some(Growth {
            ceiling: 200.0,
            ..dearer(1.0, 100.0, 20.0, 60.0)
        });
    });
    // 100 and 200; the 300 of the third is more than whoever plays it will pay.
    near(bolts(&limited), 200.0, 10.0);
}

#[test]
fn what_is_paid_once_is_paid_by_the_first_use_alone() {
    let switched = holding(150.0, |key| {
        key.mana_cost = 10.0;
        key.mana_first = 100.0;
    });
    // 110 for the first and 10 for each of the four after it.
    near(bolts(&switched), 500.0, 10.0);
}

#[test]
fn mana_that_takes_its_time_comes_back_bit_by_bit() {
    let dry = holding(1000.0, |key| key.mana_cost = 100.0);
    let dry = Fighter {
        current_mana: Some(0.0),
        ..dry
    };
    let mut potion = Ability {
        range: 1000.0,
        ..Ability::default()
    };
    let back = packet(PacketEffect::Mana, 300.0, Aim::Caster);
    potion.packets = vec![combat::Packet {
        delivery: Delivery::OverTime { seconds: 20.0 },
        ..back
    }];
    let fed = with(
        dry.clone(),
        Effect::Triggered {
            on: Event::Start,
            when: Vec::new(),
            does: Box::new(potion),
        },
    );
    near(bolts(&dry), 0.0, 1.0);
    near(bolts(&fed), 300.0, 20.0);
}

#[test]
fn a_landed_cast_returns_resource_once_across_its_targets() {
    let casts = |targets: usize, returns: bool| {
        let fighter = holding(100.0, |key| {
            key.cooldown = 1.0;
            key.mana_cost = 60.0;
            key.shape = Shape::Area { targets: 2.0 };
        });
        let fighter = if returns {
            with(
                fighter,
                Effect::Triggered {
                    on: Event::Landed(Counted::ability(0)),
                    when: Vec::new(),
                    does: Box::new(Ability {
                        packets: vec![packet(PacketEffect::Mana, 20.0, Aim::Caster)],
                        ..Ability::default()
                    }),
                },
            )
        } else {
            fighter
        };
        let enemies = vec![dummy(); targets];
        all_of(&[fighter], &enemies).mine[0].casts
    };

    let plain = casts(1, false);
    let one_enemy = casts(1, true);
    let two_enemies = casts(2, true);
    assert!(one_enemy > plain, "one enemy: {one_enemy:.2}, plain: {plain:.2}");
    near(two_enemies, one_enemy, 0.01);
}
