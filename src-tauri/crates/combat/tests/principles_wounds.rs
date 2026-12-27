//! Cutting an enemy's healing is worth the more, the more they heal, and nothing against those who
//! do not, in a fight of any size.

mod common;

use combat::{Aim, Effect, Fighter, PacketEffect, Scene};
use common::dummy::packet;
use common::{gain, profiles};

const SIZES: [(Scene, usize); 4] = [
    (Scene::Lane, 1),
    (Scene::Encounter, 1),
    (Scene::TeamFight, 3),
    (Scene::TeamFight, 5),
];

/// The first `size` roles, who get back `share` of the damage they do and nothing else.
fn healing(size: usize, share: f64) -> Vec<Fighter> {
    let mut team = profiles::five();
    team.truncate(size);
    for fighter in &mut team {
        (fighter.stats.health_per_5, fighter.stats.omnivamp) = (0.0, share);
        for ability in &mut fighter.abilities {
            let packets = &mut ability.packets;
            packets.retain(|packet| packet.effect != PacketEffect::Heal);
        }
    }
    team
}

/// What it is worth to the first of a team that attacks, and what a key with it is to a mage.
fn worth(scene: Scene, size: usize, theirs: &[Fighter]) -> [f64; 2] {
    let mut mine = healing(size, 0.0);
    let on_attacks = gain(scene, &mine, theirs, |f| {
        f.effects.push(Effect::AntiHeal { seconds: 3.0 });
    });
    mine[0] = profiles::mage();
    let by_keys = gain(scene, &mine, theirs, |f| {
        for key in &mut f.abilities {
            let wound = PacketEffect::Wound { seconds: 3.0 };
            key.packets.push(packet(wound, 0.0, Aim::Enemy));
        }
    });
    [on_attacks, by_keys]
}

#[test]
fn cutting_healing_is_worth_what_there_is_to_cut() {
    for (scene, size) in SIZES {
        let found = [0.0, 0.1, 0.2, 0.3].map(|share| worth(scene, size, &healing(size, share)));
        for (what, name) in ["on attacks", "by keys"].iter().enumerate() {
            let [none, some, more, most] = found.map(|worth| worth[what]);
            let line = format!("{scene:?} {size}, {name}: {none} {some:.2} {more:.2} {most:.2}");
            assert_eq!(none, 0.0, "{line}");
            assert!(
                some > 0.4 && more > 1.5 * some && most > 1.1 * more,
                "{line}"
            );
        }
    }
}
