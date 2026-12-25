//! Income, length of the match and scene weights: rising, falling and smooth.

use advisor::economy::{duration, income};
use advisor::{encounters, people, pressure, scene_weights, Lane, Situation};

const LANES: [Lane; 5] = [
    Lane::Top,
    Lane::Jungle,
    Lane::Middle,
    Lane::Bottom,
    Lane::Support,
];

#[test]
fn gold_and_level_only_rise() {
    for lane in LANES {
        for step in 1..120 {
            let (before, after) = (f64::from(step - 1) * 0.5, f64::from(step) * 0.5);
            assert!(income::gold_at(lane, after) >= income::gold_at(lane, before));
            assert!(income::level_at(lane, after) >= income::level_at(lane, before));
        }
        assert_eq!(income::gold_at(lane, 0.0), 500.0);
        assert!(income::level_at(lane, 60.0) <= 18.0);
    }
    assert!(income::gold_at(Lane::Support, 20.0) < income::gold_at(Lane::Middle, 20.0));
}

#[test]
fn the_projection_starts_from_the_real_gold_and_keeps_the_pace() {
    let now = 15.0;
    let usual = income::gold_at(Lane::Top, now);
    for earned in [usual * 0.6, usual, usual * 1.5] {
        let same = income::projected_gold(Lane::Top, now, earned, now);
        assert!((same - earned).abs() < 1e-9);
    }
    let more = |earned| income::projected_gold(Lane::Top, now, earned, 25.0) - earned;
    assert!(more(usual * 1.5) > more(usual));
    assert!(more(usual) > more(usual * 0.6));
}

#[test]
fn the_match_is_ever_less_likely_to_still_be_going() {
    assert_eq!(duration::ongoing(10.0), 1.0);
    for minute in 18..60 {
        assert!(duration::ongoing(f64::from(minute + 1)) < duration::ongoing(f64::from(minute)));
    }
    assert!(duration::ongoing(24.0) > 0.85);
    assert!(duration::ongoing(46.0) < 0.1);
    assert!((duration::ongoing_from(35.0, 35.0) - 1.0).abs() < 1e-12);
}

#[test]
fn fights_come_up_as_often_as_in_real_matches_and_without_steps() {
    let calm = Situation::default();
    for lane in LANES {
        let mut last = scene_weights(lane, 5.0, &calm, 5.0);
        for step in 1..200 {
            let minute = 5.0 + f64::from(step) * 0.2;
            let here = scene_weights(lane, 5.0, &calm, minute);
            // People die 0.22 times a minute: once in fifteen trades early in a lane, once in
            // three fights later.
            let all: f64 = here.iter().sum();
            assert!((0.2..1.8).contains(&all), "{lane:?} at {minute}: {here:?}");
            for (a, b) in here.iter().zip(last) {
                assert!((a - b).abs() < 0.05, "{lane:?} steps at {minute}");
            }
            last = here;
        }
    }
}

#[test]
fn lanes_come_first_and_teams_last() {
    let calm = Situation::default();
    for lane in LANES {
        let at = |minute| scene_weights(lane, 3.0, &calm, minute);
        let (early, late) = (at(4.0), at(30.0));
        if lane == Lane::Jungle {
            assert_eq!(early[0], 0.0, "nobody shares the jungle");
        } else {
            assert!(early[0] > early[1] + early[2], "{lane:?}: {early:?}");
        }
        assert!(late[2] > late[1] && late[1] > late[0], "{lane:?}: {late:?}");
        assert!(late[0] < 0.01, "{lane:?}: {late:?}");
    }
    assert!(people(5.0) < 3.2 && people(30.0) > 3.4);
}

#[test]
fn whoever_is_ahead_comes_looking_for_me() {
    let of = |leads: &[f64]| Situation {
        leads: leads.to_vec(),
        ..Situation::default()
    };
    let at = |leads: &[f64], minute| scene_weights(Lane::Middle, 12.0, &of(leads), minute);
    let (safe, chased) = (at(&[], 13.0), at(&[2500.0], 13.0));
    assert!(chased[1] > 1.2 * safe[1]);
    assert_eq!((chased[0], chased[2]), (safe[0], safe[2]));
    // It wears off, and those behind leave me alone.
    assert!(at(&[2500.0], 40.0)[1] < 1.05 * at(&[], 40.0)[1]);
    assert!(at(&[-2500.0], 13.0)[1] < safe[1]);
    assert!((pressure(&[0.0; 5], 12.0) - 1.0).abs() < 1e-12);
    assert!(pressure(&[f64::NAN, f64::INFINITY], 12.0).is_finite());
    let usual = encounters(Lane::Middle, 12.0, &[], 13.0);
    let now = encounters(Lane::Middle, 12.0, &[2500.0], 13.0);
    assert!((usual.all() - 1.0).abs() < 1e-9);
    // They find me more often; I find nobody more often for it.
    assert!(now
        .found
        .iter()
        .zip(usual.found)
        .all(|(now, usual)| *now > usual));
    assert_eq!(now.finds, usual.finds);
}

#[test]
fn towers_down_bring_the_later_game_closer() {
    let pushed = Situation {
        towers_down: 8,
        ..Situation::default()
    };
    let calm = scene_weights(Lane::Bottom, 14.0, &Situation::default(), 16.0);
    let fallen = scene_weights(Lane::Bottom, 14.0, &pushed, 16.0);
    assert!(fallen[2] > calm[2]);
    assert!(fallen[0] < calm[0]);
}

#[test]
fn the_deadlier_the_fights_the_fewer_it_takes_for_as_many_deaths() {
    let calm = Situation::default();
    let twice = Situation {
        deadly: calm.deadly.map(|scene| scene.map(|chance| 2.0 * chance)),
        ..Situation::default()
    };
    for minute in [3.0, 10.0, 17.5, 40.0] {
        let usual = scene_weights(Lane::Top, minute, &calm, minute);
        let fewer = scene_weights(Lane::Top, minute, &twice, minute);
        for (usual, fewer) in usual.iter().zip(fewer) {
            assert!((usual - 2.0 * fewer).abs() < 1e-9, "at {minute}");
        }
    }
    let broken = Situation {
        deadly: [[0.0, f64::NAN, -1.0]; 3],
        ..Situation::default()
    };
    for minute in [5.0, 10.0, 15.0, 30.0] {
        let all = scene_weights(Lane::Top, minute, &broken, minute);
        assert!(
            all.iter().all(|w| w.is_finite() && (0.0..20.0).contains(w)),
            "{all:?}"
        );
    }
}
