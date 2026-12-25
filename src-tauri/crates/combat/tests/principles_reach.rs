//! Nothing hurts from where it cannot reach, whatever else the fighter is casting.

mod common;

use combat::{
    Ability, Aim, Control, ControlKind, Counted, DamageType, Effect, Fighter, Formula,
    PacketEffect, Scene, Strike,
};
use common::dummy::{dummy, packet};
use common::{fight, melee};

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
