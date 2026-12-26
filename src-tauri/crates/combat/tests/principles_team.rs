//! Principles about reach, control and playing as a team, on synthetic fighters.

mod common;

use combat::{
    Ability, Aim, AllyPick, Control, ControlKind, DamageType, Fighter, Formula, Packet,
    PacketEffect, Scene, Shape, Slow,
};
use common::dummy::all_of;
use common::{body, bolt, fight, gain, margin, melee, ranged};

#[test]
fn a_short_reach_gains_from_speed_and_less_once_it_already_reaches() {
    let team = [melee(1500.0, 220.0, 1.0)];
    let faster = |f: &mut Fighter| f.stats.move_speed += 60.0;
    let kiter = [ranged(1500.0, 180.0, 1.0, 600.0)];
    let brawler = [melee(1500.0, 180.0, 1.0)];
    for scene in [Scene::Lane, Scene::TeamFight] {
        let against_range = gain(scene, &team, &kiter, faster);
        let in_reach = gain(scene, &team, &brawler, faster);
        assert!(against_range > 0.2, "{scene:?}: {against_range:.2}");
        assert!(
            against_range > 2.0 * in_reach.abs(),
            "{scene:?}: {against_range:.2} against range, {in_reach:.2} in reach"
        );
    }
}

#[test]
fn a_short_reach_gains_from_a_dash() {
    let mut mine = melee(1500.0, 110.0, 1.0);
    mine.abilities = vec![bolt(DamageType::Physical, 50.0, 8.0, 150.0)];
    let kiter = [ranged(1500.0, 90.0, 1.0, 600.0)];
    let value = gain(Scene::TeamFight, &[mine], &kiter, |f| {
        f.abilities[0].dash = 400.0
    });
    assert!(value > 0.2, "{value:.2}");
}

#[test]
fn an_allys_slow_lets_the_melee_control_land_more() {
    let mut brawler = melee(2000.0, 90.0, 1.0);
    brawler.abilities = vec![Ability {
        cooldown: 6.0,
        range: 150.0,
        controls: vec![Control {
            kind: ControlKind::Stun,
            seconds: 1.0,
        }],
        ..Ability::default()
    }];
    let mut peel = ranged(1200.0, 40.0, 1.0, 600.0);
    peel.abilities = vec![bolt(DamageType::Magic, 50.0, 4.0, 900.0)];
    let mut slowing = peel.clone();
    slowing.abilities[0].slows = vec![Slow {
        share: 0.5,
        seconds: 4.0,
    }];
    let theirs = [
        ranged(1500.0, 90.0, 1.0, 600.0),
        ranged(1500.0, 90.0, 1.0, 600.0),
    ];
    let controlled =
        |ally: Fighter| all_of(&[brawler.clone(), ally], &theirs).mine[0].control_seconds;
    let (without, with) = (controlled(peel), controlled(slowing));
    // Busy with the one it already reaches, the brawler seldom gets to the other: 0.09 s more.
    assert!(
        with > without + 0.05,
        "without {without:.2}, with {with:.2}"
    );
}

/// A support whose only deed is a shield on the ally `pick` points at.
fn support(pick: AllyPick) -> Fighter {
    let mut fighter = body(1500.0);
    fighter.stats.attack_range = 550.0;
    fighter.abilities = vec![Ability {
        cooldown: 4.0,
        range: 800.0,
        packets: vec![Packet {
            effect: PacketEffect::Shield {
                seconds: 3.0,
                magic_only: false,
            },
            amount: Formula::flat(250.0),
            delivery: combat::Delivery::Instant,
            aim: Aim::Ally(pick),
            crit: false,
        }],
        ..Ability::default()
    }];
    fighter
}

#[test]
fn a_shield_is_worth_more_on_the_strongest_ally() {
    let carry = ranged(1200.0, 200.0, 1.2, 550.0);
    let weak = ranged(1200.0, 30.0, 0.8, 550.0);
    let theirs = [
        ranged(1800.0, 100.0, 1.0, 550.0),
        ranged(1800.0, 100.0, 1.0, 550.0),
        ranged(1800.0, 100.0, 1.0, 550.0),
    ];
    let with = |pick| {
        margin(
            Scene::TeamFight,
            &[support(pick), carry.clone(), weak.clone()],
            &theirs,
        )
    };
    let (strong, feeble) = (with(AllyPick::Strongest), with(AllyPick::Weakest));
    assert!(
        strong > feeble + 0.2,
        "strongest {strong:.2}, weakest {feeble:.2}"
    );
}

#[test]
fn area_damage_is_worth_more_in_a_team_fight_than_in_a_duel() {
    let mut mage = ranged(1500.0, 50.0, 1.0, 550.0);
    mage.abilities = vec![bolt(DamageType::Magic, 250.0, 5.0, 700.0)];
    let wide = |f: &mut Fighter| f.abilities[0].shape = Shape::Area { targets: 3.0 };
    let dummy = ranged(1800.0, 70.0, 1.0, 550.0);
    let duel = gain(
        Scene::TeamFight,
        std::slice::from_ref(&mage),
        std::slice::from_ref(&dummy),
        wide,
    );
    let team: Vec<Fighter> = std::iter::once(mage)
        .chain(std::iter::repeat_n(dummy.clone(), 4))
        .collect();
    let five = gain(Scene::TeamFight, &team, &vec![dummy; 5], wide);
    assert_eq!(duel, 0.0);
    assert!(five > 0.3, "{five:.2}");
}

#[test]
fn a_tank_that_only_absorbs_still_adds_to_the_team() {
    let carry = ranged(1200.0, 300.0, 1.2, 550.0);
    let theirs = [
        ranged(1800.0, 200.0, 1.0, 550.0),
        ranged(1800.0, 200.0, 1.0, 550.0),
    ];
    let mine = |tank_health: f64| {
        let tank = melee(tank_health, 0.0, 0.0);
        fight(Scene::TeamFight, &[tank, carry.clone()], &theirs)
    };
    let alone = margin(Scene::TeamFight, std::slice::from_ref(&carry), &theirs);
    let (small, big) = (mine(1500.0), mine(3500.0));
    assert!(small.margin > alone + 0.5);
    assert!(big.margin > small.margin + 0.5);
    assert!(big.mine[0].damage_absorbed > 500.0);
    assert_eq!(big.mine[0].damage_dealt, 0.0);
}
