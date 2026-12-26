//! What to go for is chosen in the match as it usually is by now; my own strength only changes it
//! when it clearly matters.

mod common;

use advisor::{advise, sketch, Held, Judge, Scene};
use common::*;

/// The match as it is for me, and as it usually is.
struct Stronger<A, B> {
    me: A,
    usual: B,
}

impl<A: Judge, B: Judge> Judge for Stronger<A, B> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        self.me.margin(held, scene, minute)
    }

    fn usual(&self) -> Option<&dyn Judge> {
        Some(&self.usual)
    }
}

/// The first of two items bought by someone with `pace` times the usual gold, to whom they are
/// worth `me`, and to anybody else 5.1 and 5.0.
fn first(me: [f64; 2], pace: f64) -> Option<u32> {
    let judge = Stronger {
        me: sum(&[(1, me[0]), (2, me[1])]),
        usual: sum(&[(1, 5.1), (2, 5.0)]),
    };
    let catalog = catalog(vec![item(1, 3000), item(2, 3000)]);
    let answer = advise(&catalog, &judge, &request(8.0, 0.0, pace), &config());
    assert_eq!(answer.order.len(), 2);
    answer.order.first().copied()
}

#[test]
fn a_hair_of_difference_for_me_changes_nothing() {
    for pace in [0.8, 1.0, 1.2] {
        assert_eq!(first([5.0, 5.1], pace), Some(1), "{pace}");
    }
}

#[test]
fn what_is_clearly_better_for_me_goes_first() {
    for pace in [0.8, 1.0, 1.2] {
        assert_eq!(first([5.0, 9.0], pace), Some(2), "{pace}");
    }
}

/// The value told is that of my own match, not of the usual one.
#[test]
fn the_gain_is_mine() {
    let items = || catalog(vec![item(1, 3000), item(2, 3000)]);
    let asked = request(8.0, 0.0, 1.0);
    let mine = || sum(&[(1, 9.0), (2, 8.0)]);
    let alone = advise(&items(), &mine(), &asked, &config());
    let judge = Stronger {
        me: mine(),
        usual: sum(&[(1, 5.0), (2, 4.0)]),
    };
    let both = advise(&items(), &judge, &asked, &config());
    assert_eq!(both.order, alone.order);
    assert!((both.gain - alone.gain).abs() < 1e-9);
}

#[test]
fn a_sketch_does_not_ask_which_of_two_equals_is_the_safest() {
    let catalog = catalog((1..=6).map(|id| item(id, 2500 + 100 * id)).collect());
    let judge = sum(&[(1, 5.0), (2, 5.1), (3, 5.2), (4, 5.3), (5, 5.4), (6, 5.5)]);
    let asked = request(8.0, 0.0, 1.0);
    let whole = advise(&catalog, &judge, &asked, &config());
    let rough = sketch(&catalog, &judge, &asked, &config());
    assert_eq!(rough.order.len(), whole.order.len());
    assert!(rough.gain <= whole.gain + 1e-9 && rough.gain > 0.95 * whole.gain);
    assert!(
        rough.calls <= whole.calls,
        "{} {}",
        rough.calls,
        whole.calls
    );
}
