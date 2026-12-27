//! Someone goes out of reach for some seconds, seldom as a step begins: what the others do with
//! themselves meanwhile must not depend on how long the steps are.

mod common;

use combat::{simulate_with_steps, Effect, Fighter, Outcome, Scene, Shape};
use common::dummy::instant_bolt;
use common::{body, margin, melee, ranged};

fn away(below: f64, seconds: f64) -> Effect {
    Effect::Stasis {
        below,
        seconds,
        cooldown: 0.0,
    }
}

/// The fight as it is, and the same with the first of `mine` out of reach for a while.
fn both(mine: &[Fighter], theirs: &[Fighter], away: &Effect, steps: f64) -> [Outcome; 2] {
    let mut with = mine.to_vec();
    with[0].effects.push(away.clone());
    [mine, &with].map(|mine| {
        simulate_with_steps(Scene::TeamFight, mine, theirs, steps)
            .unwrap_or_else(|error| panic!("{error}"))
    })
}

/// Four keys at hand and nobody else to use them on: those left wait for it to come back, and none
/// is wasted on someone who is not there, be it out of reach or down with a second life to come.
#[test]
fn nobody_uses_a_key_on_someone_out_of_reach() {
    let mut foe = body(1.0e6);
    foe.stats.attack_range = 5000.0;
    foe.stats.mana = 1.0e6;
    foe.abilities = vec![instant_bolt(250.0, 60.0); 4];
    let again = |health_share: f64, delay: f64| Effect::Revive {
        health_share,
        delay,
        cooldown: 0.0,
    };
    let gone = [
        (away(0.5, 1.0), 600, 0.012),
        (away(0.5, 2.0), 600, 0.012),
        (again(0.3, 4.0), 300, 0.02),
        (again(0.5, 1.0), 300, 0.02),
        (again(0.8, 2.0), 300, 0.02),
    ];
    for (gone, least, limit) in gone {
        for health in (least..=least + 500).step_by(50).map(f64::from) {
            let mut mine = body(health);
            mine.stats.attack_range = 5000.0;
            let [usual, fine] = [1.0, 0.05].map(|steps| {
                let (mine, foe) = (std::slice::from_ref(&mine), std::slice::from_ref(&foe));
                both(mine, foe, &gone, steps)[1].mine[0].deaths
            });
            assert!(
                (usual - fine).abs() < limit,
                "{health} of health, {gone:?}: {usual:.4} deaths for {fine:.4}"
            );
        }
    }
}

/// With allies further back, whoever was on it walks over to them in the meantime. In seconds of
/// margin, of which being away is worth up to one.
#[test]
fn whoever_was_on_someone_out_of_reach_turns_to_the_others() {
    for size in [2, 3, 5] {
        let mut off = Vec::new();
        for (damage, n) in [130.0, 200.0]
            .iter()
            .flat_map(|&d| (0..17).map(move |n| (d, n)))
        {
            let mut mine = vec![ranged(2500.0, 150.0, 1.2, 800.0); size];
            mine[0] = melee(400.0 + 100.0 * f64::from(n), 80.0, 1.0);
            let theirs = vec![melee(2500.0, damage, 1.0); size];
            let [usual, fine] = [1.0, 0.05].map(|steps| {
                let [without, with] = both(&mine, &theirs, &away(0.35, 2.5), steps);
                with.margin - without.margin
            });
            off.push(usual - fine);
        }
        let mean = |of: fn(&f64) -> f64| off.iter().map(of).sum::<f64>() / off.len() as f64;
        let (apart, leaning) = (mean(|x| x.abs()), mean(|x| *x));
        assert!(
            apart < 0.12 && leaning.abs() < 0.035,
            "{size} a side: {apart:.4} s apart, {leaning:+.4} on average"
        );
    }
}

/// Falls as a step ends or as the next one begins, a hair of health apart, with a second life to
/// come: what was meant for it goes to the others from then on, areas too, for each of them is aimed
/// at someone. Nor does it hold back those of its team who want to leave.
#[test]
fn falling_a_step_sooner_with_a_life_to_come_is_no_cliff() {
    let mut foe = body(3000.0);
    foe.stats.attack_range = 600.0;
    foe.abilities = vec![instant_bolt(150.0, 1.5)];
    foe.abilities[0].range = 600.0;
    foe.abilities[0].shape = Shape::Area { targets: 5.0 };
    for size in [2, 3, 5] {
        let theirs = vec![foe.clone(); size];
        let mut mine = vec![ranged(1500.0, 120.0, 1.0, 600.0); size];
        mine[0].effects.push(Effect::Revive {
            health_share: 0.5,
            delay: 3.0,
            cooldown: 0.0,
        });
        let mut at = |health: i32| {
            mine[0].stats.health = f64::from(health);
            margin(Scene::TeamFight, &mine, &theirs)
        };
        let found: Vec<f64> = (200..=1400).map(&mut at).collect();
        for (health, pair) in (201..).zip(found.windows(2)) {
            let jump = (pair[1] - pair[0]).abs();
            assert!(
                jump < 0.08,
                "{size} a side, {health} of health: {jump:.3} s"
            );
        }
    }
}
