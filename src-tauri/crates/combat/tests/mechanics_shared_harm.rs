//! Two owners of the same item do not add up on an enemy: damage, what makes it take more, and
//! what wears its resistances down.

mod common;

use combat::{Ability, Aim, BoostStat, Effect, Fighter, PacketEffect, Shared};
use common::dummy::{all_of, dummy, gunner, near, packet, turret, with};

fn group(share: f64) -> Option<Shared> {
    Some(Shared {
        group: 7,
        seconds: 5.0,
        share,
    })
}

/// Damage two of `mine` do to a dummy with 100 armor.
fn both(one: Fighter, other: Fighter) -> f64 {
    let mut target = dummy();
    target.stats.armor = 100.0;
    all_of(&[one, other], &[target])
        .mine
        .iter()
        .map(|done| done.damage_dealt)
        .sum()
}

/// A bolt of 100 true damage once a fight, and nothing else.
fn once(shared: Option<Shared>) -> Fighter {
    let mut fighter = gunner(1.0e6);
    fighter.stats.base_attack_damage = 0.0;
    fighter.abilities[0].shared = shared;
    fighter
}

#[test]
fn shared_damage_is_done_once_and_a_part() {
    near(both(once(None), once(None)), 200.0, 1.0);
    near(both(once(group(0.0)), once(group(0.0))), 100.0, 1.0);
    near(both(once(group(0.25)), once(group(0.25))), 125.0, 1.0);
    // Someone alone in the group loses nothing.
    near(both(once(group(0.0)), once(None)), 200.0, 1.0);
}

/// A turret that takes 20% of damage reduction from whom it is aimed at, without end.
fn exposing(shared: Option<Shared>) -> Fighter {
    let mut fighter = turret();
    fighter.abilities = vec![Ability {
        cooldown: 4.0,
        range: 1000.0,
        packets: vec![packet(
            PacketEffect::Boost {
                stat: BoostStat::DamageReduction,
                seconds: 8.0,
            },
            0.2,
            Aim::Enemy,
        )],
        shared,
        ..Ability::default()
    }];
    fighter
}

#[test]
fn a_shared_weakness_is_not_made_twice_as_deep() {
    let none = both(turret(), turret());
    let one = both(exposing(None), turret()) - none;
    let two = both(exposing(None), exposing(None)) - none;
    let shared = both(exposing(group(0.0)), exposing(group(0.0))) - none;
    assert!(one > 0.1 * none, "{one:.0} on {none:.0}");
    assert!(two > 1.8 * one, "one {one:.0}, two {two:.0}");
    assert!(
        (shared - one).abs() < 0.05 * one,
        "one {one:.0}, shared {shared:.0}"
    );
}

fn wearing(group: Option<u32>) -> Fighter {
    with(
        turret(),
        Effect::Shred {
            armor: 0.05,
            magic_resist: 0.0,
            max_stacks: 6.0,
            group,
        },
    )
}

#[test]
fn a_pile_of_shred_belongs_to_the_enemy() {
    let none = both(turret(), turret());
    let one = both(wearing(None), turret()) - none;
    let two = both(wearing(None), wearing(None)) - none;
    let shared = both(wearing(Some(3)), wearing(Some(3))) - none;
    let alone = both(wearing(Some(3)), turret()) - none;
    near(alone, one, 1.0);
    assert!(two > 1.6 * one, "one {one:.0}, two {two:.0}");
    // Two fill the same pile sooner, and it is no higher.
    assert!(
        shared >= one && shared < 1.15 * one,
        "one {one:.0}, shared {shared:.0}"
    );
}
