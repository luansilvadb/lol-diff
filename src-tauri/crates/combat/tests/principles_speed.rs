//! What 1000 gold of move speed has to be worth, and against whom.

mod common;

use combat::{Fighter, Scene};
use common::profiles::{bruiser, mage, marksman, SPEED};
use common::{gain, melee, ranged};

const SCENES: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::TeamFight];

fn worth(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
    gain(scene, mine, theirs, SPEED.1)
}

/// Someone easy to bring down: where nobody is in danger nothing is worth much.
fn weak(mut one: Fighter) -> Fighter {
    one.stats.health *= 0.6;
    one
}

#[test]
fn speed_pays_most_against_skill_shots_and_whoever_has_to_reach() {
    let mut aimed = mage();
    aimed.abilities.truncate(3);
    let mut sure = aimed.clone();
    sure.abilities.iter_mut().for_each(|a| a.aimed = false);
    let shooter = weak(ranged(1800.0, 200.0, 1.0, 550.0));
    let walking = weak(melee(1800.0, 200.0, 1.0));
    for scene in SCENES {
        for me in [marksman(), bruiser(), mage()] {
            let me = [weak(me)];
            let dodging = worth(scene, &me, std::slice::from_ref(&aimed));
            let standing = worth(scene, &me, std::slice::from_ref(&sure));
            assert!(
                dodging > 0.15 && dodging > 1.5 * standing,
                "{scene:?}: skill shots {dodging:.2}, targeted {standing:.2}"
            );
        }
        // An ambush starts in reach, so there it only pays to get away: as much from either.
        if scene != Scene::Encounter {
            let mine = std::slice::from_ref(&shooter);
            let walker = worth(scene, mine, std::slice::from_ref(&walking));
            let reacher = worth(scene, mine, mine);
            assert!(
                walker > 2.0 * reacher.max(0.0) && walker > 0.2,
                "{scene:?}: from a melee {walker:.2}, from a shooter {reacher:.2}"
            );
        }
    }
}
