//! Damage that reaches a side target, and the kinds of healing that follow it.

use combat::{
    simulate_explained, Ability, Aim, Channel, Counted, DamageType, Effect, Fighter, Formula,
    NthBeside, Packet, PacketEffect, Rule, Scene, Source, Strike,
};

use super::common::{self, bolt, dummy::dummy};

fn made(key: Ability, steal: f64, vamp: f64) -> Fighter {
    let mut fighter = Fighter {
        stats: combat::Stats {
            health: 20_000.0,
            attack_speed: 0.0,
            life_steal: steal,
            omnivamp: vamp,
            ..combat::Stats::default()
        },
        level: 11,
        abilities: vec![key],
        ..Fighter::default()
    };
    fighter.stats.move_speed = 340.0;
    fighter
}

fn proof(mine: Fighter, theirs: &[Fighter]) -> (f64, f64, f64, f64) {
    let (outcome, parts) = match simulate_explained(Scene::TeamFight, &[mine], theirs) {
        Ok(found) => found,
        Err(error) => panic!("{error}"),
    };
    let aid = parts
        .iter()
        .filter(|part| part.mine && part.fighter == 0 && part.source == Source::Sustain)
        .map(|part| part.aid)
        .sum();
    let stored = parts
        .iter()
        .filter(|part| part.mine && part.fighter == 0 && part.source == Source::Effect(0))
        .map(|part| part.damage)
        .sum();
    (outcome.mine[0].damage_dealt, aid, outcome.mine[0].casts, stored)
}

fn time_to_kill(mine: Fighter, theirs: &[Fighter]) -> f64 {
    let tuning = combat::Tuning {
        bunched: 100.0,
        escape: 0.0,
        ..combat::Tuning::default()
    };
    match combat::simulate_tuned(Scene::TeamFight, &[mine], theirs, &tuning) {
        Ok(outcome) => outcome.time_to_kill,
        Err(error) => panic!("{error}"),
    }
}

fn physical_key(side_hit: bool) -> Ability {
    let mut key = bolt(DamageType::Physical, 100.0, 1000.0, 600.0);
    key.cast_time = 0.0;
    key.life_steal = 1.0;
    if side_hit {
        key.packets.push(Packet {
            effect: PacketEffect::Damage(DamageType::Physical),
            amount: Formula::flat(100.0),
            delivery: combat::Delivery::Instant,
            aim: Aim::Splash { targets: 1.0 },
            crit: false,
        });
    }
    key
}

fn beside_fighter(vamp: f64) -> Fighter {
    let mut fighter = made(physical_key(false), 0.2, vamp);
    fighter.effects.push(Effect::NthBeside(NthBeside {
        counted: Counted::ability(0),
        every: 1,
        targets: 1.0,
        hits: vec![Strike::new(DamageType::Physical, Formula::flat(40.0))],
    }));
    fighter
}

#[test]
fn side_damage_does_not_steal_life_without_its_own_rule() {
    let foes = [dummy(), dummy()];
    let plain = proof(made(physical_key(false), 0.2, 0.0), &foes);
    let splash = proof(made(physical_key(true), 0.2, 0.0), &foes);
    assert!(splash.2 > 0.0 && plain.2 > 0.0);
    assert!(splash.0 / splash.2 > plain.0 / plain.2 + 20.0, "{plain:?} {splash:?}");
    assert!((splash.1 / splash.2 - plain.1 / plain.2).abs() < 0.5, "{plain:?} {splash:?}");
}

#[test]
fn omnivamp_counts_damage_on_the_side_target() {
    let foes = [dummy(), dummy()];
    let plain = proof(made(physical_key(false), 0.0, 0.2), &foes);
    let splash = proof(made(physical_key(true), 0.0, 0.2), &foes);
    assert!(splash.0 / splash.2 > plain.0 / plain.2 + 20.0, "{plain:?} {splash:?}");
    assert!(splash.1 / splash.2 > plain.1 / plain.2 + 2.0, "{plain:?} {splash:?}");
}

#[test]
fn a_counted_hit_can_damage_enemies_beside_its_target() {
    let foes = [dummy(), dummy()];
    let plain = proof(made(physical_key(false), 0.2, 0.0), &foes);
    let beside = proof(beside_fighter(0.0), &foes);
    assert!(beside.3 > 0.0, "{beside:?}");
    assert!(beside.0 / beside.2 > plain.0 / plain.2 + 10.0, "{plain:?} {beside:?}");
    assert!(
        (beside.1 / beside.2 - plain.1 / plain.2).abs() < 0.5,
        "{plain:?} {beside:?}"
    );
}

#[test]
fn omnivamp_counts_damage_from_hits_beside_the_target() {
    let foes = [dummy(), dummy()];
    let plain = proof(made(physical_key(false), 0.0, 0.2), &foes);
    let beside = proof(beside_fighter(0.2), &foes);
    assert!(beside.3 > 0.0, "{beside:?}");
    assert!(beside.0 / beside.2 > plain.0 / plain.2 + 10.0, "{plain:?} {beside:?}");
    assert!(beside.1 / beside.2 > plain.1 / plain.2 + 1.0, "{plain:?} {beside:?}");
}

#[test]
fn a_secondary_counted_hit_adds_damage_while_the_stack_is_held() {
    let damage = |more| {
        let mut key = bolt(DamageType::Physical, 100.0, 1000.0, 600.0);
        key.cast_time = 0.0;
        key.shape = combat::Shape::Area { targets: 2.0 };
        let mut fighter = made(key, 0.0, 0.0);
        fighter.effects.push(Effect::Stored {
            counted: Counted::ability(0),
            max: 2,
            release: None,
            while_held: vec![Strike::new(DamageType::Physical, Formula::flat(10.0))],
            first: Vec::new(),
            each: Vec::new(),
            at_max: combat::Bonus::default(),
        });
        if more {
            fighter.effects.push(Effect::Rule(Rule::HitsMore {
                abilities: 1,
                hits: 2.0,
            }));
        }
        proof(fighter, &[dummy(), dummy()]).3
    };
    let one = damage(false);
    let two = damage(true);
    assert!(two > one * 1.5, "one {one:.1}, two {two:.1}");
}

#[test]
fn release_keeps_every_target_hit_and_its_life_steal() {
    let mut key = bolt(DamageType::Physical, 100_000.0, 1.0, 600.0);
    key.cast_time = 0.0;
    key.range = 10_000.0;
    key.shape = combat::Shape::Area { targets: 1.1 };
    key.life_steal = 1.0;
    let mut weak = common::body(100.0);
    weak.stats.armor = 1000.0;
    weak.stats.attack_range = 5000.0;
    let foes = [weak.clone(), dummy()];
    let released = proof(made(key.clone(), 0.2, 0.0), &foes);
    assert!(released.2 > 0.0 && released.1 > 0.0, "{released:?}");
    let ttk = time_to_kill(made(key, 0.2, 0.0), &foes);
    assert!(ttk > 11.5, "target spill shortened the fight: {ttk}");
}

#[test]
fn a_channel_keeps_every_target_hit_and_its_life_steal() {
    let mut key = bolt(DamageType::Physical, 100_000.0, 1.0, 600.0);
    key.cast_time = 0.0;
    key.range = 10_000.0;
    key.shape = combat::Shape::Area { targets: 1.1 };
    key.life_steal = 1.0;
    key.channel = Some(Channel {
        seconds: 0.25,
        per_second: 1.0,
        on_hit: 0.0,
        replaces_attacks: false,
    });
    let mut weak = common::body(100.0);
    weak.stats.armor = 1000.0;
    weak.stats.attack_range = 5000.0;
    let foes = [weak.clone(), dummy()];
    let channeled = proof(made(key.clone(), 0.2, 0.0), &foes);
    assert!(channeled.2 > 0.0 && channeled.1 > 0.0, "{channeled:?}");
    let ttk = time_to_kill(made(key, 0.2, 0.0), &foes);
    assert!(ttk > 49.5, "target spill shortened the fight: {ttk}");
}
