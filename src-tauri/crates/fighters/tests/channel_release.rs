//! A channel keeps the part of its damage it has accumulated before an interruption.

mod common;

use combat::{simulate_explained, Ability, Control, ControlKind, Fighter, Scene, Source, Stats};
use common::{at_11, fighter};

fn nunu() -> Fighter {
    let mut made = fighter(&at_11("Nunu"), &[]);
    let ultimate = made.abilities[3].clone();
    made.abilities = vec![ultimate];
    made.abilities[0].cooldown = 120.0;
    made.effects.clear();
    made.stats.base_attack_damage = 0.0;
    made.stats.health = 1_000_000.0;
    made.stats.base_health = 1_000_000.0;
    made
}

fn enemy(interrupts: bool) -> Fighter {
    let mut made = Fighter {
        level: 11,
        stats: Stats {
            health: 1_000_000.0,
            base_health: 1_000_000.0,
            base_attack_damage: 0.0,
            ..Stats::default()
        },
        ..Fighter::default()
    };
    if interrupts {
        made.abilities.push(Ability {
            cooldown: 120.0,
            range: 2_000.0,
            lands_after: 1.5,
            controls: vec![Control { kind: ControlKind::Stun, seconds: 0.5 }],
            ..Ability::default()
        });
    }
    made
}

fn ultimate_damage(interrupted: bool) -> f64 {
    let (_, parts) = simulate_explained(Scene::TeamFight, &[nunu()], &[enemy(interrupted)])
        .expect("both fighters can fight");
    parts
        .iter()
        .filter(|part| part.mine && part.fighter == 0 && part.source == Source::Ability(0))
        .map(|part| part.damage)
        .sum()
}

#[test]
fn nunus_ultimate_releases_its_accumulated_damage_when_interrupted() {
    let (complete, interrupted) = (ultimate_damage(false), ultimate_damage(true));
    assert!(complete > 0.0, "the uninterrupted ultimate deals damage");
    assert!(
        interrupted > 0.0 && interrupted < complete,
        "the interrupted ultimate keeps part of its damage: {interrupted:.0} of {complete:.0}"
    );
}
