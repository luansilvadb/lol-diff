//! A purchase must not make my side worse. In duels of attacks alone this holds strictly. With
//! abilities, effects and teams it holds on average and in nearly every fight; the shares below are
//! what the model does today, so that a change that makes it worse shows up. Most of what is left
//! goes away with much finer steps. What stays comes from the fight itself: whoever reaches farther
//! fights a duel from farther, where its own skill shots are easier to walk out of; haste spends
//! mana sooner and casting takes time from attacks; more health means more damage from shares of
//! maximum health; and in a team, whoever is tough and backs off faster leaves those after it to
//! someone who is not.

mod common;

use combat::{DamageType, Scene};
use common::criteria::{changes, matches, only, Match, SITUATIONS};
use common::nudges::{Change, ARMOR, MAGIC_RESIST, PURCHASES};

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
        for change in [ARMOR, MAGIC_RESIST].into_iter().chain(PURCHASES) {
            let name = change.0;
            let worst = changes(scene, &set, change)
                .into_iter()
                .fold(f64::INFINITY, f64::min);
            // Range in an ambush moves where the fight starts from: the widest allowance.
            let allowed = if name == "range" { 0.35 } else { 0.2 };
            assert!(worst >= -allowed, "{scene:?}: {name} cost {worst:.3} s");
        }
    }
}

/// Share of fights allowed to lose over 0.1 s: positions weigh most in big fights.
fn allowed(name: &str, size: usize) -> f64 {
    match (name, size) {
        ("range", 5) => 0.02,
        ("range", 2) => 0.035,
        ("range", _) => 0.055,
        ("move speed", 5) => 0.05,
        _ => 0.0201,
    }
}

fn check(scene: Scene, size: usize, set: &[Match], change: Change) {
    let found = changes(scene, set, change);
    let hurt = found.iter().filter(|c| **c < -0.1).count() as f64 / found.len() as f64;
    let mean = found.iter().sum::<f64>() / found.len() as f64;
    let name = change.0;
    assert!(
        hurt <= allowed(name, size) && mean > 0.0,
        "{scene:?} {size}: {name} hurts in {hurt:.3}, worth {mean:.3}"
    );
}

#[test]
fn with_everything_a_purchase_seldom_hurts() {
    for (scene, size) in SITUATIONS {
        let set = matches(32, size, 150);
        for (change, kind) in [
            (ARMOR, DamageType::Physical),
            (MAGIC_RESIST, DamageType::Magic),
        ] {
            let mut against = set.clone();
            against.iter_mut().for_each(|m| only(&mut m.1, kind));
            check(scene, size, &against, change);
        }
        for change in PURCHASES {
            check(scene, size, &set, change);
        }
    }
}
