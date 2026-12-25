//! A small change in a stat moves the margin a little. A jump here would make two nearly equal
//! items rank by luck.

mod common;

use combat::{Fighter, Scene, Stats};
use common::random::team;
use common::rng::Rng;
use common::{margin, melee};

const SITUATIONS: [(Scene, usize); 4] = [
    (Scene::Lane, 1),
    (Scene::Encounter, 1),
    (Scene::Lane, 2),
    (Scene::TeamFight, 5),
];

fn nudged(mine: &[Fighter], nudge: impl Fn(&mut Stats)) -> Vec<Fighter> {
    let mut mine = mine.to_vec();
    nudge(&mut mine[0].stats);
    mine
}

#[test]
fn a_change_too_small_to_matter_does_not_matter() {
    let nudges: [fn(&mut Stats); 5] = [
        |s| s.health += 1.0e-6,
        |s| s.bonus_attack_damage += 1.0e-7,
        |s| s.ability_haste += 1.0e-7,
        |s| s.attack_range += 1.0e-7,
        |s| s.move_speed += 1.0e-7,
    ];
    for (scene, size) in SITUATIONS {
        let mut rng = Rng::new(20);
        for round in 0..300 {
            let (mine, theirs) = (team(&mut rng, size), team(&mut rng, size));
            let nudge = nudges[round % nudges.len()];
            let change =
                margin(scene, &nudged(&mine, nudge), &theirs) - margin(scene, &mine, &theirs);
            assert!(
                change.abs() < 1.0e-3,
                "{scene:?} {size}, round {round}: jumped {change:.3} s"
            );
        }
    }
}

#[test]
fn two_points_of_health_rarely_move_more_than_half_a_second() {
    for (scene, size) in SITUATIONS {
        let mut rng = Rng::new(21);
        let mut changes: Vec<f64> = (0..400)
            .map(|_| {
                let (mine, theirs) = (team(&mut rng, size), team(&mut rng, size));
                let more = nudged(&mine, |s| s.health += 2.0);
                (margin(scene, &more, &theirs) - margin(scene, &mine, &theirs)).abs()
            })
            .collect();
        changes.sort_by(f64::total_cmp);
        let (p99, max) = (changes[395], changes[399]);
        assert!(
            p99 < 0.5 && max < 2.5,
            "{scene:?} {size}: {p99:.3} {max:.3}"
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
