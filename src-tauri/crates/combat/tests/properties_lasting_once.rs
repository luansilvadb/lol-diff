//! What comes once, as health runs out: it puts a death off by its own seconds, whichever step of
//! the fight it comes in and however long that is.

mod common;

use combat::{simulate_with_steps, Effect, Formula, Outcome, Scene};
use common::dummy::{near, stretch};
use common::lasting::{steady, SECONDS};

const SIZES: [usize; 3] = [1, 3, 5];

/// With these someone lives for 2.5 to 10 s in a duel, and for up to 31 s in a fight of ten.
const HEALTH: [f64; 4] = [250.0, 400.0, 650.0, 1000.0];

/// The usual steps, and a twentieth of them.
const STEPS: [f64; 2] = [1.0, 0.05];

/// How long someone who cannot die, or stays out of reach, goes on for: all it takes is to be told
/// when that ends.
const EXACT: f64 = 0.01;

/// A team in which each one has `effects`, against as many who never fall.
fn fight(size: usize, health: f64, effects: &[Effect], steps: f64) -> Outcome {
    let mut frail = steady();
    frail.stats.health = health;
    frail.effects.extend_from_slice(effects);
    let (mine, theirs) = (vec![frail; size], vec![steady(); size]);
    simulate_with_steps(Scene::TeamFight, &mine, &theirs, steps)
        .unwrap_or_else(|error| panic!("{error}"))
}

fn floor(seconds: f64) -> Effect {
    Effect::Undying {
        seconds,
        cooldown: 0.0,
    }
}

fn away(seconds: f64) -> Effect {
    Effect::Stasis {
        below: 0.3,
        seconds,
        cooldown: 0.0,
    }
}

fn shield(seconds: f64) -> Effect {
    Effect::Lifeline {
        below: 0.3,
        shield: Formula::flat(1.0e5),
        heal: Formula::flat(0.0),
        seconds,
        magic_only: false,
        cooldown: 0.0,
    }
}

#[test]
fn it_puts_a_death_off_by_its_seconds() {
    for (size, seconds) in SIZES.iter().flat_map(|&n| SECONDS.map(|s| (n, s))) {
        // A shield is there while its holder is being hit, so all its seconds are of that.
        let hit = seconds * stretch(2.0 * size as f64);
        let all = [
            (floor(seconds), seconds),
            (away(seconds), seconds),
            (shield(seconds), hit),
        ];
        for (health, steps) in HEALTH.iter().flat_map(|&h| STEPS.map(|s| (h, s))) {
            let plain = fight(size, health, &[], steps).time_to_die;
            for (effect, longer) in &all {
                let dies = fight(size, health, std::slice::from_ref(effect), steps).time_to_die;
                near(dies - plain, *longer, EXACT);
            }
        }
    }
}

/// Up again after its seconds, with half of its health to lose once more; and the same after those
/// in which it could not die.
#[test]
fn a_second_life_comes_after_its_seconds() {
    for (size, delay) in SIZES.iter().flat_map(|&n| SECONDS.map(|s| (n, s))) {
        let life = Effect::Revive {
            health_share: 0.5,
            delay,
            cooldown: 0.0,
        };
        // Of the longest hardly any fight gets to the second death, and its moment is not told.
        for (health, steps) in HEALTH[..3].iter().flat_map(|&h| STEPS.map(|s| (h, s))) {
            let dies = |effects: &[Effect]| fight(size, health, effects, steps).time_to_die;
            let twice = 1.5 * dies(&[]) + delay;
            near(dies(std::slice::from_ref(&life)), twice, EXACT);
            near(dies(&[life.clone(), floor(1.0)]), twice + 1.0, EXACT);
        }
    }
}

/// Someone may die sooner than on average, and what keeps it up then counts from that moment.
#[test]
fn a_death_put_off_is_worth_its_seconds() {
    for (size, seconds) in SIZES.iter().flat_map(|&n| SECONDS.map(|s| (n, s))) {
        for health in HEALTH {
            let [usual, fine] = STEPS.map(|steps| {
                let with = fight(size, health, &[floor(seconds)], steps).margin;
                with - fight(size, health, &[], steps).margin
            });
            assert!(fine > 0.0);
            near(usual, fine, 0.01);
        }
    }
}
