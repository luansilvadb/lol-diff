//! Between starts that are as good as each other, the one that stays good when the match turns out
//! a little different.

mod common;

use advisor::{advise, Held, Judge, Scene};
use common::*;

/// The match as it looks, and as it is if the enemies buy other things.
struct Either<A, B>(A, B);

impl<A: Judge, B: Judge> Judge for Either<A, B> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        self.0.margin(held, scene, minute)
    }

    fn elsewhere(&self) -> Option<&dyn Judge> {
        Some(&self.1)
    }
}

/// What is bought first when the two items are worth `here` in the match as it looks and
/// `elsewhere` in the other one.
fn first(here: [f64; 2], elsewhere: Option<[f64; 2]>) -> u32 {
    let catalog = catalog(vec![item(1, 3000), item(2, 3000)]);
    let worth = |[one, two]: [f64; 2]| sum(&[(1, one), (2, two)]);
    let asked = request(8.0, 0.0, 1.0);
    let answer = match elsewhere {
        Some(other) => {
            let judge = Either(worth(here), worth(other));
            advise(&catalog, &judge, &asked, &config())
        }
        None => advise(&catalog, &worth(here), &asked, &config()),
    };
    answer.order[0]
}

#[test]
fn a_hair_does_not_beat_what_is_good_in_more_matches() {
    assert_eq!(first([5.0, 5.05], None), 2);
    assert_eq!(first([5.0, 5.05], Some([5.0, 3.0])), 1);
    assert_eq!(first([5.0, 5.05], Some([3.0, 5.0])), 2);
}

#[test]
fn what_is_clearly_better_here_is_not_given_up() {
    assert_eq!(first([5.0, 8.0], Some([5.0, 1.0])), 2);
}
