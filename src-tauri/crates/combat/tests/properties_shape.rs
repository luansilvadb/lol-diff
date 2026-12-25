//! Properties that must hold for any input, over many fighters drawn with a fixed seed: same
//! input, same output; list order is irrelevant; swapping sides flips the sign.

mod common;

use combat::{simulate, Effect, Fighter, Formula, Scene, SimError, MAX_CASTS, MAX_TRIGGERED};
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
fn of_two_lines_of_health_the_higher_is_crossed_first() {
    // Both in one step: what the higher one does may keep health off the lower.
    let stasis = |below| Effect::Stasis {
        below,
        seconds: 2.5,
        cooldown: 0.0,
    };
    let lifeline = |below| Effect::Lifeline {
        below,
        shield: Formula::flat(200.0),
        heal: Formula::default(),
        seconds: 3.0,
        magic_only: false,
        cooldown: 0.0,
    };
    let mut rng = Rng::new(3);
    for (high, low) in [(stasis(0.4), stasis(0.3)), (lifeline(0.4), lifeline(0.3))] {
        for _ in 0..100 {
            let (mine, theirs) = (team(&mut rng, 2), team(&mut rng, 2));
            let having = |first: &Effect, second: &Effect| {
                let mut mine = mine.clone();
                mine[0].effects = vec![first.clone(), second.clone()];
                fight(Scene::TeamFight, &mine, &theirs).margin
            };
            assert_eq!(having(&high, &low), having(&low, &high));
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
    let with = |abilities, effects| {
        let mut fighter = body(1000.0);
        fighter.abilities = vec![combat::Ability::default(); abilities];
        fighter.effects = vec![
            combat::Effect::Triggered {
                on: combat::Event::Every,
                when: Vec::new(),
                does: Box::new(combat::Ability::default()),
            };
            effects
        ];
        [fighter]
    };
    let refused = Some(SimError::TooManyAbilities);
    let most = with(MAX_CASTS, MAX_TRIGGERED);
    assert!(simulate(Scene::Lane, &most, &one).is_ok());
    for greedy in [with(MAX_CASTS + 1, 0), with(0, MAX_TRIGGERED + 1)] {
        assert_eq!(simulate(Scene::Lane, &greedy, &one).err(), refused);
    }
    assert_eq!(
        simulate(Scene::Lane, &[], &one).err(),
        Some(SimError::EmptySide)
    );
    assert_eq!(
        simulate(Scene::Lane, &one, &six).err(),
        Some(SimError::TooManyFighters)
    );
}
