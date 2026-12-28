//! Who is not among the living, whether an egg or still at it past death: no ally heals it, and no
//! bond holds to or from it.

use combat::{Aim, AllyPick, DamageType, Effect, Fighter, Outcome, PacketEffect, Rule};

use crate::common::dummy::{all_of, caster, flat, packet, with};
use crate::common::{body, melee};

/// As an egg from the first blow on, and for longer than the fight lasts.
fn egg(health: f64) -> Fighter {
    let mut fighter = body(health);
    fighter.current_health = Some(1.0);
    let hatch = Rule::Hatch {
        health_share: 1.0,
        delay: 100.0,
        cooldown: 0.0,
    };
    with(fighter, Effect::Rule(hatch))
}

/// Heals everyone of its team by `amount` every second.
fn healer(amount: f64) -> Fighter {
    let heal = packet(PacketEffect::Heal, amount, Aim::Ally(AllyPick::All));
    let mut healer = caster(1.0, vec![heal]);
    healer.stats.health = 1.0e6;
    healer.stats.base_attack_damage = 0.0;
    healer
}

fn killer() -> Fighter {
    melee(1.0e6, 200.0, 1.0)
}

/// The fight of `first` beside `second` against one who hurts whom it gets to.
fn fight(first: Fighter, second: Fighter) -> Outcome {
    all_of(&[first, second], &[killer()])
}

#[test]
fn an_egg_is_not_healed_back() {
    let taken = |first: Fighter, heal| fight(first, healer(heal)).mine[0].damage_absorbed;
    let (bare, helped) = (taken(egg(2000.0), 0.0), taken(egg(2000.0), 500.0));
    assert!((bare - helped).abs() < 0.01 * bare, "{bare:.0} {helped:.0}");
    // The same healing keeps one who is alive on its feet, to take far more.
    let (alive, kept) = (taken(body(2000.0), 0.0), taken(body(2000.0), 500.0));
    assert!(kept > 1.5 * alive, "{alive:.0} {kept:.0}");
}

fn vow() -> [Rule; 2] {
    let redirect = Rule::Redirect {
        share: 0.3,
        of: AllyPick::Strongest,
        within: 1.0e4,
    };
    let vamp = Rule::AllyVamp {
        share: 0.5,
        of: AllyPick::Strongest,
        within: 1.0e4,
    };
    [redirect, vamp]
}

/// What the holder of a bond takes and is spared, beside `ally`.
fn holder(ally: Fighter, bound: bool) -> (f64, f64) {
    let mut holder = melee(1.0e6, 0.0, 1.0);
    if bound {
        holder.effects.extend(vow().map(Effect::Rule));
    }
    let held = fight(holder, ally).mine[0];
    (held.damage_absorbed, held.damage_prevented)
}

#[test]
fn a_bond_holds_neither_to_an_egg() {
    let (mut ally, mut shell) = (body(1.0e6), egg(1.0e6));
    for fighter in [&mut ally, &mut shell] {
        fighter.stats.base_attack_damage = 100.0;
        fighter.stats.attack_speed = 1.0;
    }
    let taken = |ally: &Fighter, bound| holder(ally.clone(), bound).0;
    assert!(taken(&ally, true) > 1.05 * taken(&ally, false));
    let (bound, free) = (taken(&shell, true), taken(&shell, false));
    assert!((bound - free).abs() < 0.01 * free, "{bound:.0} {free:.0}");
}

#[test]
fn a_bond_holds_neither_to_one_past_its_death() {
    let past = Rule::PastDeath {
        seconds: 30.0,
        casts: false,
        attacks: true,
        hits: flat(100.0),
        attack_speed: None,
    };
    let mut ally = melee(1.0e6, 100.0, 1.0);
    ally.effects.push(Effect::Rule(past));
    let mut ghost = ally.clone();
    ghost.stats.health = 1.0;
    let spared = |ally: &Fighter| holder(ally.clone(), true).1 - holder(ally.clone(), false).1;
    assert!(spared(&ally) > 300.0, "{}", spared(&ally));
    assert!(spared(&ghost) < 0.05 * spared(&ally), "{}", spared(&ghost));
}

#[test]
fn nothing_heals_the_dead_back() {
    let mut ghost = body(1.0);
    ghost.stats.base_attack_damage = 100.0;
    ghost.stats.attack_speed = 1.0;
    let outcome = fight(ghost, healer(500.0));
    assert!(outcome.mine[0].deaths > 0.99, "{}", outcome.mine[0].deaths);
}

#[test]
fn what_hurts_is_not_what_the_egg_does() {
    // Stunned all along: an egg neither attacks nor casts.
    let mut shell = egg(1.0e6);
    shell.stats.base_attack_damage = 100.0;
    shell.stats.attack_speed = 1.0;
    shell.abilities = vec![crate::common::bolt(DamageType::True, 300.0, 1.0, 900.0)];
    let outcome = fight(shell, body(1.0e6));
    assert!(outcome.mine[0].damage_dealt < 500.0, "{}", outcome.mine[0].damage_dealt);
}
