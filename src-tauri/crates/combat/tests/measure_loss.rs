//! What a fight is worth: everything counts by the chance of the fight having got there, and the
//! side that is losing leaves as far as nothing holds it.

mod common;

use combat::{simulate_tuned, DamageType, Delivery, Fighter, Outcome, Scene, Slow, Tuning};
use common::dummy::{dummy, near, turret};
use common::profiles::blow;
use common::{body, margin, melee, ranged};

fn at(tuning: &Tuning, mine: &Fighter, theirs: &Fighter) -> Outcome {
    let sides = [mine, theirs].map(std::slice::from_ref);
    match simulate_tuned(Scene::TeamFight, sides[0], sides[1], tuning) {
        Ok(outcome) => outcome,
        Err(error) => panic!("{error}"),
    }
}

/// A fight nobody leaves, half of which are over by `half` seconds.
fn over_by(half: f64) -> Tuning {
    Tuning {
        fight_seconds: half,
        escape: 0.0,
        ..Tuning::default()
    }
}

#[test]
fn damage_counts_by_the_chance_of_the_fight_getting_there() {
    // The chance halves at `half` and falls as a bell, down to nothing where 8% would be left.
    for half in [4.0, 8.0] {
        let bell = |t: f64| (-(t / half) * (t / half) * std::f64::consts::LN_2).exp();
        let slice = 0.001;
        let area: f64 = (0..30_000)
            .map(|n| (bell((f64::from(n) + 0.5) * slice) - 0.08).max(0.0) / 0.92 * slice)
            .sum();
        let found = at(&over_by(half), &turret(), &dummy());
        near(
            found.mine[0].damage_dealt,
            100.0 * area,
            0.01 * 100.0 * area,
        );
    }
}

#[test]
fn a_death_late_in_the_fight_costs_less_than_an_early_one() {
    // They fall after 2 s or after 10, and nobody is hurt on my side.
    let victim = |health| ranged(health, 0.0, 1.0, 1000.0);
    let deaths = |health| at(&over_by(8.0), &turret(), &victim(health)).theirs[0].deaths;
    let (soon, late) = (deaths(200.0), deaths(1000.0));
    assert!(soon > 0.95, "{soon:.2}");
    assert!(late < 0.49 && late > 0.3, "{late:.2}");
    // And nobody dies more than once, nor without being hurt.
    assert_eq!(
        at(&over_by(8.0), &turret(), &victim(200.0)).mine[0].deaths,
        0.0
    );
}

#[test]
fn legs_let_the_loser_leave_and_a_slow_keeps_it() {
    // The weak one is caught by someone just as fast, from the same distance.
    let strong = ranged(2500.0, 160.0, 1.0, 550.0);
    let weak = ranged(1500.0, 80.0, 1.0, 550.0);
    let staying = Tuning {
        escape: 0.0,
        ..Tuning::default()
    };
    let gain = |tuning: &Tuning, side: usize, buy: fn(&mut Fighter)| {
        let mut sides = [strong.clone(), weak.clone()];
        let before = at(tuning, &sides[0], &sides[1]).margin;
        buy(&mut sides[side]);
        at(tuning, &sides[0], &sides[1]).margin - before
    };
    let faster = |f: &mut Fighter| f.stats.move_speed += 80.0;
    let leaving = Tuning::default();
    assert!(gain(&leaving, 1, faster) < gain(&staying, 1, faster) - 0.1);
    assert!(gain(&leaving, 0, faster) > gain(&staying, 0, faster) + 0.1);
    let sticky = |f: &mut Fighter| {
        let mut ability = common::bolt(DamageType::True, 0.0, 3.0, 600.0);
        ability.slows = vec![Slow {
            share: 0.4,
            seconds: 2.0,
        }];
        f.abilities.push(ability);
    };
    assert!(gain(&leaving, 0, sticky) > gain(&staying, 0, sticky) + 0.1);
}

#[test]
fn who_is_ahead_changes_hands_without_a_jump() {
    let theirs = [melee(2000.0, 100.0, 1.0)];
    let mut last = f64::NAN;
    for health in (1800..=2200).step_by(2) {
        let found = margin(
            Scene::TeamFight,
            &[melee(f64::from(health), 100.0, 1.0)],
            &theirs,
        );
        assert!(
            last.is_nan() || (0.0..0.1).contains(&(found - last)),
            "at {health}: {last:.3} to {found:.3}"
        );
        last = found;
    }
}

#[test]
fn damage_done_at_once_is_worth_more_than_the_same_spread_out() {
    // 900 damage on landing or over twelve seconds, on someone it never comes close to killing.
    let foe = [melee(6000.0, 100.0, 1.0)];
    // As far back as the others: keeping away is worth twelve times as much as the damage.
    let mut idle = body(3000.0);
    idle.stats.attack_range = 900.0;
    let mut sudden = idle.clone();
    sudden.abilities = vec![blow(DamageType::True, 900.0, (0.0, 0.0), 60.0, 900.0)];
    let mut steady = sudden.clone();
    steady.abilities[0].packets[0].delivery = Delivery::OverTime { seconds: 12.0 };
    let at = |mine: Fighter| margin(Scene::TeamFight, &[mine], &foe);
    let none = at(idle);
    let (sudden, steady) = (at(sudden) - none, at(steady) - none);
    assert!(steady > 0.0, "{steady:.2}");
    assert!(
        sudden > 2.8 * steady,
        "at once {sudden:.4}, spread {steady:.4}"
    );
}
