//! What distance does: nothing hurts from where it cannot reach, a dash that needs an enemy gets
//! nobody out, and reaching farther is only one more place to fight from.

mod common;

use combat::{
    Ability, Aim, Control, ControlKind, Counted, DamageType, Effect, Fighter, Formula,
    PacketEffect, Scene, Strike,
};
use common::criteria::{changes, matches};
use common::dummy::{dummy, packet};
use common::nudges::PURCHASES;
use common::{fight, gain, melee, ranged};

/// A harmless enemy that pins whoever it faces from far away, and so never has to come closer.
fn jailer() -> Fighter {
    let mut fighter = dummy();
    fighter.abilities = vec![Ability {
        cooldown: 1.0,
        range: 5000.0,
        controls: vec![Control {
            kind: ControlKind::Root,
            seconds: 10.0,
        }],
        ..Ability::default()
    }];
    fighter
}

/// A melee fighter with a heal of its own and every effect that could hurt without an attack
/// landing.
fn healer() -> Fighter {
    let mut fighter = melee(2000.0, 100.0, 1.0);
    fighter.stats.attack_range = 125.0;
    fighter.abilities = vec![Ability {
        cooldown: 2.0,
        packets: vec![packet(PacketEffect::Heal, 100.0, Aim::Caster)],
        ..Ability::default()
    }];
    let hits = vec![Strike::new(DamageType::True, Formula::flat(100.0))];
    fighter.effects = vec![
        Effect::Burn {
            applied: Counted::ability(0),
            seconds: 5.0,
            hits: hits.clone(),
        },
        Effect::Echo {
            ability: 0,
            copied: Counted::ability(0).abilities,
            seconds: 5.0,
            hits: hits.clone(),
        },
        Effect::Proxy {
            ability: Some(0),
            max: 3,
            seconds: 10.0,
            hits: hits.clone(),
            replaces_attacks: false,
            interval: 0.0,
            on_hit: 0.0,
        },
        Effect::OnCooldown {
            counted: Counted::ability(0),
            cooldown: 1.0,
            hits: hits.clone(),
        },
        Effect::Armed {
            ability: 0,
            held: 2,
            flight_seconds: 1.0,
            hits,
        },
    ];
    fighter
}

#[test]
fn casting_on_itself_reaches_nobody() {
    for scene in [Scene::Lane, Scene::Encounter, Scene::TeamFight] {
        let outcome = fight(scene, &[healer()], &[jailer()]);
        let dealt = outcome.mine[0].damage_dealt;
        assert!(dealt < 1.0e-6, "{scene:?}: {dealt:.0} from out of reach");
    }
}

#[test]
fn a_dash_that_needs_an_enemy_helps_nobody_out_of_an_ambush() {
    let mut mine = ranged(1500.0, 80.0, 0.8, 550.0);
    mine.stats.move_speed = 330.0;
    let mut hunter = melee(2200.0, 160.0, 1.2);
    hunter.stats.move_speed = 380.0;
    let dash = |needs_enemy: bool| {
        gain(
            Scene::Encounter,
            std::slice::from_ref(&mine),
            std::slice::from_ref(&hunter),
            |f| {
                f.abilities.push(Ability {
                    cooldown: 12.0,
                    dash: 600.0,
                    dash_needs_enemy: needs_enemy,
                    range: 600.0,
                    ..Ability::default()
                });
            },
        )
    };
    let (away, towards) = (dash(false), dash(true));
    assert!(away > 0.2, "{away:.2}");
    assert!(towards < 0.5 * away, "away {away:.2}, towards {towards:.2}");
}

#[test]
fn reaching_farther_seldom_hurts_a_team() {
    let range = PURCHASES[6];
    assert_eq!(range.0, "range");
    for (scene, size) in [(Scene::Lane, 2), (Scene::TeamFight, 5)] {
        let found = changes(scene, &matches(32, size, 200), range);
        let hurt = found.iter().filter(|c| **c < -0.1).count();
        let worst = found.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            hurt <= 16 && worst > -2.0,
            "{scene:?} {size}: hurts {hurt} of 200, at worst {worst:.2}"
        );
    }
}
