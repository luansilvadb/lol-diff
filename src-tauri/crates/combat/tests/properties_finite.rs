//! Whatever comes in, what goes out is a number: no infinity, no NaN, no negative contribution.

mod common;

use combat::{Fighter, Outcome, Scene};
use common::random::{fighter, team};
use common::rng::Rng;
use common::{body, fight};

/// What a fighter can lose at most, in seconds: its bar and a death, at 10 s each.
const EACH: f64 = 20.0;

const SCENES: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::TeamFight];

fn finite(outcome: &Outcome) -> bool {
    let times = [outcome.time_to_kill, outcome.time_to_die, outcome.margin];
    times.iter().all(|t| t.is_finite())
        && outcome.mine.iter().chain(&outcome.theirs).all(|c| {
            [
                c.damage_dealt,
                c.damage_absorbed,
                c.damage_prevented,
                c.control_seconds,
                c.deaths,
            ]
            .iter()
            .all(|v| v.is_finite() && *v >= 0.0)
                && c.deaths <= 1.0
        })
}

#[test]
fn every_answer_is_finite() {
    let mut rng = Rng::new(3);
    for _ in 0..1000 {
        let sizes = (1 + rng.below(5), 1 + rng.below(5));
        let (mine, theirs) = (team(&mut rng, sizes.0), team(&mut rng, sizes.1));
        for scene in SCENES {
            let outcome = fight(scene, &mine, &theirs);
            assert!(finite(&outcome));
            let most = EACH * sizes.0.max(sizes.1) as f64;
            assert!(outcome.margin.abs() <= most, "{}", outcome.margin);
        }
    }
}

/// Numbers no game would send, which must still not poison the sums.
fn broken(rng: &mut Rng) -> Fighter {
    let mut odd = fighter(rng);
    let values = [f64::NAN, f64::INFINITY, -f64::INFINITY, -1.0e9, 0.0, 1.0e12];
    let mut pick = |value: &mut f64| {
        if rng.chance(0.3) {
            *value = values[rng.below(values.len())];
        }
    };
    let s = &mut odd.stats;
    for value in [
        &mut s.health,
        &mut s.armor,
        &mut s.magic_resist,
        &mut s.base_attack_damage,
        &mut s.ability_power,
        &mut s.attack_speed,
        &mut s.crit_chance,
        &mut s.ability_haste,
        &mut s.armor_pen,
        &mut s.move_speed,
        &mut s.attack_range,
        &mut s.mana,
        &mut s.tenacity,
    ] {
        pick(value);
    }
    for ability in &mut odd.abilities {
        pick(&mut ability.cooldown);
        pick(&mut ability.range);
        pick(&mut ability.cast_time);
        pick(&mut ability.dash);
        for packet in &mut ability.packets {
            pick(&mut packet.amount.flat);
            for term in &mut packet.amount.terms {
                pick(&mut term.coef);
            }
        }
    }
    odd.current_health = rng.chance(0.3).then(|| values[rng.below(values.len())]);
    odd
}

#[test]
fn broken_numbers_still_give_finite_answers() {
    let mut rng = Rng::new(4);
    for _ in 0..600 {
        let mine = [broken(&mut rng), broken(&mut rng)];
        let theirs = [broken(&mut rng), broken(&mut rng)];
        for scene in SCENES {
            let outcome = fight(scene, &mine, &theirs);
            assert!(finite(&outcome), "{outcome:?}");
        }
    }
}

#[test]
fn nobody_able_to_hurt_is_a_finite_draw() {
    let supports = [body(2000.0), body(2000.0)];
    for scene in [Scene::Lane, Scene::TeamFight] {
        let outcome = fight(scene, &supports, &supports);
        assert!(finite(&outcome));
        assert_eq!(outcome.margin, 0.0);
        assert!(outcome.time_to_kill < 200.0);
    }
}

#[test]
fn the_most_one_sided_fights_stay_within_bounds() {
    let mut giant = body(1.0e6);
    giant.stats.base_attack_damage = 1.0e5;
    giant.stats.attack_speed = 2.5;
    giant.stats.attack_range = 650.0;
    let giants = vec![giant; 5];
    let crumbs = [body(1.0)];
    for scene in SCENES {
        for (mine, theirs, sign) in [(&giants[..], &crumbs[..], 1.0), (&crumbs, &giants, -1.0)] {
            let margin = fight(scene, mine, theirs).margin;
            assert!(
                (0.0..=EACH).contains(&(sign * margin)),
                "{scene:?}: {margin}"
            );
        }
    }
}
