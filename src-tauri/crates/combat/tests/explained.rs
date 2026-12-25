//! The explanation adds up to what the outcome says, and asking for it changes nothing.

mod common;

use combat::{simulate, simulate_explained, Scene};
use common::random::team;
use common::rng::Rng;

#[test]
fn the_parts_add_up_to_the_outcome() {
    let mut rng = Rng::new(7);
    for _ in 0..150 {
        let (mine, theirs) = (team(&mut rng, 3), team(&mut rng, 3));
        for scene in [Scene::Lane, Scene::Encounter, Scene::TeamFight] {
            let (Ok(plain), Ok((outcome, parts))) = (
                simulate(scene, &mine, &theirs),
                simulate_explained(scene, &mine, &theirs),
            ) else {
                panic!("drawn teams are always valid");
            };
            assert_eq!(plain.margin, outcome.margin);
            for (side, team) in [(true, &outcome.mine), (false, &outcome.theirs)] {
                for (i, whole) in team.iter().enumerate() {
                    let own = parts.iter().filter(|p| p.mine == side && p.fighter == i);
                    let damage: f64 = own.clone().map(|p| p.damage).sum();
                    let control: f64 = own.map(|p| p.control_seconds).sum();
                    let slack = 1.0 + 0.02 * whole.damage_dealt;
                    assert!(
                        (damage - whole.damage_dealt).abs() <= slack,
                        "{scene:?}: damage {damage:.0} against {:.0}",
                        whole.damage_dealt
                    );
                    assert!(
                        (control - whole.control_seconds).abs() < 0.05,
                        "{scene:?}: control {control:.2} against {:.2}",
                        whole.control_seconds
                    );
                }
            }
        }
    }
}
