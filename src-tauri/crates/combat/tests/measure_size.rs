//! The more people, the longer a fight and the smaller the part of it each one spends fighting:
//! about (2 / people)^0.7. The same rule for any line-up.

mod common;

use combat::{simulate_tuned, Fighter, Scene, Tuning};
use common::dummy::{all_of, dummy, gunner, near, tireless};
use common::ranged;

fn stretch(people: f64) -> f64 {
    (people / 2.0).powf(0.7)
}

#[test]
fn the_same_health_to_take_down_lasts_longer_with_more_people() {
    let one = ranged(2000.0, 100.0, 1.0, 1000.0);
    let still = ranged(2000.0, 0.0, 0.0, 1000.0);
    let kill = |mine: usize, theirs: usize| {
        let sides = [vec![one.clone(); mine], vec![still.clone(); theirs]];
        all_of(&sides[0], &sides[1]).time_to_kill
    };
    let alone = kill(1, 1);
    near(alone, 20.0, 0.1);
    for (mine, theirs) in [(2, 2), (3, 3), (5, 5), (3, 2), (2, 1), (5, 1)] {
        let (people, ratio) = ((mine + theirs) as f64, theirs as f64 / mine as f64);
        near(kill(mine, theirs), alone * ratio * stretch(people), 0.5);
    }
}

#[test]
fn a_cooldown_brings_as_many_more_uses_as_the_fight_is_longer() {
    // One use every 25 s, over the 30 seconds each one spends fighting.
    let uses = |people: usize| {
        let mut mine = gunner(25.0);
        mine.stats.base_attack_damage = 0.0;
        let team: Vec<Fighter> = vec![mine; people / 2];
        all_of(&team, &vec![dummy(); people / 2]).mine[0].damage_dealt / 100.0
    };
    for people in [2, 4, 6, 10] {
        let seconds = 30.0 * stretch(people as f64);
        near(uses(people), 1.0 + (seconds / 25.0).floor(), 0.1);
    }
}

#[test]
fn only_a_large_fight_keeps_each_one_fighting_for_longer() {
    // Seconds that each person of the recorded fights spent fighting, by how many were there: they
    // hardly change up to six, and grow once most of both teams have come. How long that is in all
    // also hangs on who falls and who leaves: `coach fights` holds it against the real ones.
    let real = [(1, 4.7), (2, 5.0), (3, 5.1), (4, 6.5)];
    let tuning = Tuning {
        escape: 0.0,
        ..tireless()
    };
    let fought = |each: usize| {
        let sides = [vec![common::dummy::turret(); each], vec![dummy(); each]];
        let found = simulate_tuned(Scene::TeamFight, &sides[0], &sides[1], &tuning);
        found.map_or(f64::NAN, |o| o.mine[0].damage_dealt) / 100.0
    };
    for (each, seconds) in real {
        let (longer, really) = (fought(each) / fought(1), seconds / real[0].1);
        assert!(
            (longer / really - 1.0).abs() < 0.08,
            "{each} a side: {longer:.2} times as long as a duel, really {really:.2}"
        );
    }
}
