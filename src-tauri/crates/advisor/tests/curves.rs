//! Income, length of the match and scene weights: rising, falling and smooth.

use advisor::economy::{duration, income};
use advisor::{scene_weights, Lane, Situation, Threat};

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
fn scene_weights_move_without_steps() {
    let calm = Situation::default();
    let hunted = Situation {
        threats: vec![Threat {
            lead: 2500.0,
            reach: 0.9,
        }],
        ..Situation::default()
    };
    for lane in LANES {
        let mut last = scene_weights(lane, 5.0, &calm, 5.0);
        for step in 1..200 {
            let minute = 5.0 + f64::from(step) * 0.2;
            let here = scene_weights(lane, 5.0, &calm, minute);
            assert!((here.iter().sum::<f64>() - 1.0).abs() < 1e-9);
            for (a, b) in here.iter().zip(last) {
                assert!((a - b).abs() < 0.05, "{lane:?} steps at {minute}");
            }
            last = here;
        }
    }
    let at = |minute| scene_weights(Lane::Top, 3.0, &calm, minute);
    assert!(at(3.0)[0] > 0.7, "{:?}", at(3.0));
    assert!(at(30.0)[2] > 0.6, "{:?}", at(30.0));
    let safe = scene_weights(Lane::Middle, 12.0, &calm, 13.0);
    let chased = scene_weights(Lane::Middle, 12.0, &hunted, 13.0);
    assert!(chased[1] > safe[1] + 0.1);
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
