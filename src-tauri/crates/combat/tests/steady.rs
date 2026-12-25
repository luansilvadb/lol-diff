//! `simulate_steady`: the average of the fight as given and two nearby ones.

mod common;

use combat::{simulate_steady, Fighter, Scene};
use common::criteria::{matches, steady, SITUATIONS};
use common::margin;

fn short(scene: Scene, team: &[Fighter]) -> Vec<Fighter> {
    let mut team = team.to_vec();
    for fighter in &mut team {
        // Nobody told it is hurt comes to a trade with a full bar.
        let usual = if scene == Scene::Lane { 0.85 } else { 1.0 };
        let start = fighter
            .current_health
            .unwrap_or(usual * fighter.stats.health);
        fighter.current_health = Some(0.94 * start);
    }
    team
}

#[test]
fn it_is_the_mean_of_the_fight_and_of_each_side_a_little_short_of_health() {
    for (scene, size) in SITUATIONS {
        for (mine, theirs) in matches(5, size, 20) {
            let by_hand = (margin(scene, &mine, &theirs)
                + margin(scene, &short(scene, &mine), &theirs)
                + margin(scene, &mine, &short(scene, &theirs)))
                / 3.0;
            let found = steady(scene, &mine, &theirs);
            assert!(
                (found - by_hand).abs() < 1.0e-9,
                "{scene:?} {size}: {by_hand:.6} by hand, {found:.6}"
            );
        }
    }
}

#[test]
fn a_mirror_stays_even_and_bad_input_is_still_refused() {
    let (team, _) = matches(6, 2, 1).remove(0);
    assert!(steady(Scene::TeamFight, &team, &team).abs() < 1.0e-9);
    assert!(simulate_steady(Scene::Lane, &team, &[]).is_err());
}
