//! Properties that must hold for any input, over many fighters drawn with a fixed seed: same
//! input, same output; list order is irrelevant; swapping sides flips the sign.

mod common;

use combat::{simulate, Fighter, Scene, SimError};
use common::random::team;
use common::rng::Rng;
use common::{body, fight};

const SCENES: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::TeamFight];

fn reversed(team: &[Fighter]) -> Vec<Fighter> {
    team.iter().rev().cloned().collect()
}

#[test]
fn the_order_of_either_list_changes_nothing() {
    let mut rng = Rng::new(1);
    for round in 0..150 {
        let size = 2 + round % 4;
        let (mine, theirs) = (team(&mut rng, size), team(&mut rng, size));
        for scene in SCENES {
            let straight = fight(scene, &mine, &theirs);
            assert_eq!(straight, fight(scene, &mine, &theirs), "not repeatable");
            let mut turned = fight(scene, &reversed(&mine), &reversed(&theirs));
            turned.mine.reverse();
            turned.theirs.reverse();
            assert_eq!(straight, turned, "round {round}, {scene:?}");
        }
    }
}

#[test]
fn swapping_the_sides_flips_the_margin() {
    let mut rng = Rng::new(2);
    for round in 0..300 {
        let size = 1 + round % 5;
        let (mine, theirs) = (team(&mut rng, size), team(&mut rng, size));
        for scene in [Scene::Lane, Scene::TeamFight] {
            let there = fight(scene, &mine, &theirs).margin;
            let back = fight(scene, &theirs, &mine).margin;
            assert!((there + back).abs() < 1e-6, "{scene:?}: {there} vs {back}");
        }
    }
}

#[test]
fn impossible_requests_are_refused() {
    let one = [body(1000.0)];
    let six = vec![body(1000.0); 6];
    let mut greedy = body(1000.0);
    greedy.abilities = vec![combat::Ability::default(); 13];
    assert_eq!(
        simulate(Scene::Lane, &[], &one).err(),
        Some(SimError::EmptySide)
    );
    assert_eq!(
        simulate(Scene::Lane, &one, &six).err(),
        Some(SimError::TooManyFighters)
    );
    assert_eq!(
        simulate(Scene::Lane, &[greedy], &one).err(),
        Some(SimError::TooManyAbilities)
    );
}
