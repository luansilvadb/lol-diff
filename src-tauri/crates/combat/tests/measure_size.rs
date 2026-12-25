//! The more people, the longer a fight and the smaller the part of it each one spends fighting:
//! about (2 / people)^0.7. The same rule for any line-up.

mod common;

use combat::{simulate_tuned, Fighter, Scene, Tuning};
use common::dummy::{all_of, dummy, gunner, near};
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
fn half_of_the_fights_break_up_by_the_time_the_real_ones_do() {
    // Seconds by the clock of the real fights in which someone was hurt: 2, 4, 6 and 10 people.
    let real = [(1, 6.5), (2, 10.2), (3, 14.1), (5, 23.0)];
    let tuning = Tuning {
        escape: 0.0,
        ..Tuning::default()
    };
    for (each, seconds) in real {
        let sides = [vec![common::dummy::turret(); each], vec![dummy(); each]];
        let found = simulate_tuned(Scene::TeamFight, &sides[0], &sides[1], &tuning);
        let dealt = found.map_or(f64::NAN, |o| o.mine[0].damage_dealt);
        // The chance falls as a bell from 1 and is cut where 3% would be left: its area is 0.98 of
        // the time by which it halves.
        let half = dealt / 100.0 / 0.98 * stretch(2.0 * each as f64);
        assert!(
            (half / seconds - 1.0).abs() < 0.15,
            "{each} a side: {half:.1} s, really {seconds}"
        );
    }
}
