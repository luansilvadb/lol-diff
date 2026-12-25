//! An aid for everyone gets to those who are where it lands, and an area that takes its time lets
//! people walk out.

mod common;

use combat::{Ability, Aim, AllyPick, Bonus, DamageType, Effect, Fighter, PacketEffect, Shape};
use common::dummy::{all_of, dummy, packet};
use common::{body, hurt, ranged};

/// Heals the team for 100 every 5 s, in an area `width` wide put down up to `range` away.
fn healer(pick: AllyPick, width: f64, range: f64, lands_after: f64) -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.current_health = Some(5.0e5);
    fighter.abilities = vec![Ability {
        cooldown: 5.0,
        width,
        range,
        lands_after,
        packets: vec![packet(PacketEffect::Heal, 100.0, Aim::Ally(pick))],
        ..Ability::default()
    }];
    fighter
}

/// Health each of the healer and an ally who stays far behind gets.
fn healed(healer: Fighter) -> [f64; 2] {
    let mut behind = ranged(1.0e6, 0.0, 0.0, 550.0);
    behind.current_health = Some(5.0e5);
    // The enemy walks up to the healer and hits no one.
    let enemy = [body(1.0e6)];
    let got = |fighter: Fighter| {
        let done = all_of(&[fighter, behind.clone()], &enemy).mine;
        // Alone in healing, the healer is credited with all of it.
        done[0].damage_prevented
    };
    let mut own = healer.clone();
    own.abilities[0].packets[0].aim = Aim::Caster;
    let all = got(healer);
    let own = got(own);
    [own, all - own]
}

#[test]
fn an_aid_reaches_who_stands_near() {
    let [own, everyone] = healed(healer(AllyPick::All, 0.0, 0.0, 0.0));
    assert!(
        (everyone - own).abs() < 1.0,
        "unknown reach: {everyone:.0} of {own:.0}"
    );
    let [own, wide] = healed(healer(AllyPick::All, 3000.0, 0.0, 0.0));
    assert!((wide - own).abs() < 1.0, "wide: {wide:.0} of {own:.0}");
    // From the front line to the back there are about 300 units.
    let [own, some] = healed(healer(AllyPick::All, 500.0, 0.0, 0.0));
    assert!(
        some > 0.2 * own && some < 0.8 * own,
        "500: {some:.0} of {own:.0}"
    );
    let [_, none] = healed(healer(AllyPick::All, 200.0, 0.0, 0.0));
    // All it gets is from before they took their places.
    assert!(none < 0.5 * some, "200: {none:.0}, 500: {some:.0}");
}

#[test]
fn all_but_the_caster_leaves_the_caster_out() {
    let [own, everyone] = healed(healer(AllyPick::All, 0.0, 0.0, 0.0));
    let [_, others] = healed(healer(AllyPick::Others, 0.0, 0.0, 0.0));
    // `healed` takes the caster's part off, which here was never given.
    assert!(
        (others - (everyone - own)).abs() < 1.0,
        "{others:.0}, {everyone:.0}"
    );
}

#[test]
fn one_that_takes_its_time_to_land_reaches_fewer() {
    let reached = |delay: f64| {
        let [own, other] = healed(healer(AllyPick::All, 550.0, 5500.0, delay));
        own + other
    };
    let (at_once, late) = (reached(0.0), reached(2.5));
    assert!(at_once > 100.0);
    assert!(late < 0.9 * at_once, "{late:.0} of {at_once:.0}");
}

#[test]
fn an_aura_loses_those_out_of_its_radius() {
    let taken = |radius: f64| {
        let mut holder = body(1.0e6);
        let armor = Bonus {
            armor: 100.0,
            ..Bonus::default()
        };
        holder.effects = vec![Effect::Aura {
            each: armor,
            radius,
        }];
        let ally = ranged(1.0e6, 0.0, 0.0, 550.0);
        let gun = ranged(1.0e6, 1000.0, 1.0, 5000.0);
        all_of(&[holder, ally], &[gun]).mine[1].damage_absorbed
    };
    let (everywhere, wide, tight) = (taken(0.0), taken(3000.0), taken(250.0));
    assert!((everywhere - wide).abs() < 1.0);
    assert!(tight > 1.5 * wide, "tight {tight:.0}, wide {wide:.0}");
}

/// Damage of an area with `lands_after` on someone who runs at `speed`.
fn landed(lands_after: f64, speed: f64) -> f64 {
    let mut mine = ranged(1.0e6, 0.0, 0.0, 1000.0);
    mine.abilities = vec![Ability {
        cooldown: 5.0,
        range: 1000.0,
        width: 250.0,
        shape: Shape::Area { targets: 3.0 },
        lands_after,
        packets: vec![hurt(DamageType::True, 100.0)],
        ..Ability::default()
    }];
    let mut runner = dummy();
    runner.stats.move_speed = speed;
    all_of(&[mine], &[runner]).mine[0].damage_dealt
}

#[test]
fn an_area_that_takes_its_time_can_be_walked_out_of() {
    let (at_once, late) = (landed(0.0, 350.0), landed(1.0, 350.0));
    assert!(late < 0.7 * at_once, "{late:.0} of {at_once:.0}");
    // Nobody walks out of what lands at once, and the slowest legs hardly get anywhere.
    assert!((landed(0.0, 0.0) - at_once).abs() < 1.0);
    let slow = landed(1.0, 0.0);
    assert!(slow > 0.8 * at_once, "{slow:.0} of {at_once:.0}");
}
