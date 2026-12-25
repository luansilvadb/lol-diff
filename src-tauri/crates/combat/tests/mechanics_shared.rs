//! Two allies with the same protection: the second one gives only a part.

mod common;

use combat::{Ability, Aim, AllyPick, Fighter, PacketEffect, Scene, Shared};
use common::dummy::{all_of, near, packet, stretch};
use common::{body, margin, ranged};

/// Shields the whole team for 100 every `cooldown` seconds; `share` is what a second one gives.
fn guard(share: Option<f64>, cooldown: f64) -> Fighter {
    let shield = PacketEffect::Shield {
        seconds: 4.0,
        magic_only: false,
    };
    let mut fighter = body(1.0e6);
    fighter.abilities = vec![Ability {
        cooldown,
        packets: vec![packet(shield, 100.0, Aim::Ally(AllyPick::All))],
        shared: share.map(|share| Shared {
            group: 7,
            seconds: 5.0,
            share,
        }),
        ..Ability::default()
    }];
    fighter
}

/// Damage kept off the team by what `mine` gives, against someone who breaks any shield.
fn kept(mine: &[Fighter]) -> f64 {
    let breaker = ranged(1.0e9, 5000.0, 1.0, 5000.0);
    let done = all_of(mine, &[breaker]).mine;
    done.iter().map(|c| c.damage_prevented).sum()
}

/// The part of these shields that is spent: all of the caster's own, and as much of the other's as
/// there is of the time in which that one is fighting.
fn found_fighting() -> f64 {
    0.5 * (1.0 + 1.0 / stretch(3.0))
}

#[test]
fn the_second_gives_its_share_and_no_more() {
    let once = 1.0e6;
    // Two shields of 100 on each of the two.
    let each = found_fighting();
    near(
        kept(&[guard(None, once), guard(None, once)]),
        400.0 * each,
        1.0,
    );
    let quarter = [guard(Some(0.25), once), guard(Some(0.25), once)];
    near(kept(&quarter), 2.0 * 125.0 * each, 1.0);
    let nothing = [guard(Some(0.0), once), guard(Some(0.0), once)];
    near(kept(&nothing), 200.0 * each, 1.0);
}

#[test]
fn alone_or_long_after_it_gives_all_of_it() {
    // One every ten seconds, each long after the last one stopped counting.
    near(
        kept(&[guard(Some(0.0), 10.0)]),
        kept(&[guard(None, 10.0)]),
        1.0,
    );
    // Another group is another thing.
    let mut other = guard(Some(0.0), 1.0e6);
    if let Some(shared) = &mut other.abilities[0].shared {
        shared.group = 8;
    }
    let both = 400.0 * found_fighting();
    near(kept(&[guard(Some(0.0), 1.0e6), other]), both, 1.0);
}

#[test]
fn two_of_the_same_are_worth_less_than_twice_one() {
    let carry = || ranged(2000.0, 150.0, 1.0, 550.0);
    let holder = |share: Option<f64>| {
        let mut fighter = guard(share, 20.0);
        (fighter.stats.health, fighter.stats.attack_range) = (2500.0, 500.0);
        fighter.abilities[0].packets[0].amount = combat::Formula::flat(300.0);
        fighter
    };
    let bare = || {
        let mut fighter = holder(None);
        fighter.abilities.clear();
        fighter
    };
    let theirs = [carry(), carry(), carry()];
    let at = |a: Fighter, b: Fighter| margin(Scene::TeamFight, &[a, b, carry()], &theirs);
    let none = at(bare(), bare());
    let one = at(holder(Some(0.3)), bare()) - none;
    let two = at(holder(Some(0.3)), holder(Some(0.3))) - none;
    assert!(one > 0.2, "{one:.2}");
    assert!(two > one && two < 1.6 * one, "one {one:.2}, two {two:.2}");
}
