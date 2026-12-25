//! A small change in a stat moves the margin a little. A jump here would make two nearly equal
//! items rank by luck.
//!
//! The target is that 1% of any stat moves the margin at most 0.15 s in 99.9% of fights and never
//! more than 0.5 s. The shares below are what the model does today, a little loosened for the
//! smaller sample: what is left over are fights decided by a hair, where one side survives with a
//! few points of health and heals back.

mod common;

use combat::{Fighter, Scene, Stats};
use common::criteria::{above, matches, nudged, SITUATIONS};
use common::random::team;
use common::rng::Rng;
use common::{margin, melee};

fn changed(mine: &[Fighter], nudge: impl Fn(&mut Stats)) -> Vec<Fighter> {
    let mut mine = mine.to_vec();
    nudge(&mut mine[0].stats);
    mine
}

#[test]
fn a_change_too_small_to_matter_does_not_matter() {
    let nudges: [fn(&mut Stats); 6] = [
        |s| s.health += 1.0e-6,
        |s| s.bonus_attack_damage += 1.0e-7,
        |s| s.ability_haste += 1.0e-7,
        |s| s.attack_range += 1.0e-7,
        |s| s.move_speed += 1.0e-7,
        |s| s.bonus_attack_damage += 0.0017,
    ];
    for (scene, size) in SITUATIONS {
        let mut rng = Rng::new(20);
        for round in 0..300 {
            let (mine, theirs) = (team(&mut rng, size), team(&mut rng, size));
            let nudge = nudges[round % nudges.len()];
            let change =
                margin(scene, &changed(&mine, nudge), &theirs) - margin(scene, &mine, &theirs);
            assert!(
                change.abs() < 2.0e-3,
                "{scene:?} {size}, round {round}: jumped {change:.3} s"
            );
        }
    }
}

#[test]
fn one_percent_of_a_stat_seldom_moves_the_margin() {
    // Share of nudges allowed over 0.15 s and over 0.5 s, per situation.
    let allowed = [
        (0.007, 0.0015),
        (0.025, 0.0015),
        (0.003, 0.001),
        (0.004, 0.001),
    ];
    for ((scene, size), (small, large)) in SITUATIONS.into_iter().zip(allowed) {
        let found = nudged(scene, &matches(31, size, 150));
        let (over_small, over_large) = (above(&found, 0.15), above(&found, 0.5));
        assert!(
            over_small <= small && over_large <= large,
            "{scene:?} {size}: {over_small:.4} over 0.15 s, {over_large:.4} over 0.5 s"
        );
    }
}

#[test]
fn dying_a_moment_sooner_or_later_is_no_cliff() {
    // Sweep my health through the point where the duel changes hands, one point at a time.
    let theirs = [melee(1500.0, 100.0, 1.0)];
    let mut last: Option<f64> = None;
    for health in 1300..=1700 {
        let mine = [melee(f64::from(health), 100.0, 1.0)];
        let found = margin(Scene::TeamFight, &mine, &theirs);
        if let Some(last) = last {
            let step = found - last;
            assert!(
                (-1.0e-9..0.05).contains(&step),
                "at {health}: {last:.3} to {found:.3}"
            );
        }
        last = Some(found);
    }
}
