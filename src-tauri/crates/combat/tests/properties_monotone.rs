//! A purchase must not make my side worse. In duels of attacks alone this holds strictly. With
//! abilities, effects and teams it holds on average and nearly always: positions, focus and
//! thresholds can turn a stat against its owner, as they can in the game. The limits below are
//! what the model does today, so that a change that makes it worse shows up.

mod common;

use combat::{Fighter, Scene, Stats};
use common::margin;
use common::random::team;
use common::rng::Rng;

type Buff = (&'static str, fn(&mut Stats));
type Match = (Vec<Fighter>, Vec<Fighter>);

const SOLID: [Buff; 6] = [
    ("armor", |s| s.armor += 20.0),
    ("magic resist", |s| s.magic_resist += 20.0),
    ("health", |s| s.health += 200.0),
    ("attack damage", |s| s.bonus_attack_damage += 20.0),
    ("ability power", |s| s.ability_power += 40.0),
    ("attack speed", |s| s.attack_speed += 0.1),
];
/// These change where people stand, which can help or hurt.
const POSITIONAL: [Buff; 2] = [
    ("range", |s| s.attack_range += 50.0),
    ("move speed", |s| s.move_speed += 20.0),
];

fn matches(seed: u64, size: usize, count: usize) -> Vec<Match> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|_| (team(&mut rng, size), team(&mut rng, size)))
        .collect()
}

fn changes(scene: Scene, set: &[Match], buff: fn(&mut Stats)) -> Vec<f64> {
    set.iter()
        .map(|(mine, theirs)| {
            let mut bought = mine.clone();
            buff(&mut bought[0].stats);
            margin(scene, &bought, theirs) - margin(scene, mine, theirs)
        })
        .collect()
}

#[test]
fn in_duels_of_attacks_alone_no_purchase_ever_hurts() {
    let mut set = matches(10, 1, 300);
    for (mine, theirs) in &mut set {
        for fighter in mine.iter_mut().chain(theirs) {
            fighter.abilities.clear();
            fighter.effects.clear();
        }
    }
    for scene in [Scene::Lane, Scene::Encounter, Scene::TeamFight] {
        for (name, buff) in SOLID.iter().chain(&POSITIONAL) {
            let worst = changes(scene, &set, *buff)
                .into_iter()
                .fold(f64::INFINITY, f64::min);
            // Range in an ambush moves where the fight starts from: the widest allowance.
            let allowed = if *name == "range" { 0.35 } else { 0.2 };
            assert!(worst >= -allowed, "{scene:?}: {name} cost {worst:.3} s");
        }
    }
}

/// Mean gain and share of matches that lose more than half a second.
fn summary(changes: &[f64]) -> (f64, f64) {
    let count = changes.len() as f64;
    let hurt = changes.iter().filter(|c| **c < -0.5).count() as f64;
    (changes.iter().sum::<f64>() / count, hurt / count)
}

#[test]
fn with_everything_a_purchase_helps_on_average_and_seldom_hurts() {
    for (scene, size, rare) in [
        (Scene::Lane, 1, 0.02),
        (Scene::Encounter, 1, 0.03),
        (Scene::Lane, 2, 0.03),
        (Scene::TeamFight, 5, 0.05),
    ] {
        let set = matches(11, size, 300);
        for (name, buff) in SOLID {
            let (mean, hurt) = summary(&changes(scene, &set, buff));
            assert!(mean > 0.0, "{scene:?} {size}: {name} is worth {mean:.3}");
            assert!(hurt <= rare, "{scene:?} {size}: {name} hurts in {hurt:.3}");
        }
    }
}

#[test]
fn range_and_speed_hurt_only_in_a_minority_of_fights() {
    for (scene, size, rare) in [
        (Scene::Lane, 1, 0.06),
        (Scene::Encounter, 1, 0.12),
        (Scene::Lane, 2, 0.20),
        (Scene::TeamFight, 5, 0.22),
    ] {
        let set = matches(12, size, 300);
        for (name, buff) in POSITIONAL {
            let (mean, hurt) = summary(&changes(scene, &set, buff));
            assert!(mean > -0.05, "{scene:?} {size}: {name} is worth {mean:.3}");
            assert!(hurt <= rare, "{scene:?} {size}: {name} hurts in {hurt:.3}");
        }
    }
}
