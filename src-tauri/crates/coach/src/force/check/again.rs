//! How far chance alone could have made it look so: the same sums over champions drawn again and
//! again from those of the lane. It holds both what matches leave unknown of each champion and
//! which champions happen to play the lane.

use super::weighed::Weighed;
use crate::draw::Draw;

/// A figure, and the interval that holds the truth 19 times in 20.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interval {
    pub worth: f64,
    pub low: f64,
    pub high: f64,
}

const TIMES: usize = 4000;

pub(super) fn again<const N: usize>(
    all: &Weighed,
    of: impl Fn(&Weighed) -> [f64; N],
) -> [Interval; N] {
    if all.0.is_empty() {
        return [Interval::default(); N];
    }
    let mut draw = Draw::new(1);
    let mut told: [Vec<f64>; N] = std::array::from_fn(|_| Vec::with_capacity(TIMES));
    for _ in 0..TIMES {
        let some = (0..all.0.len()).map(|_| all.0[draw.below(all.0.len())]);
        for (told, one) in told.iter_mut().zip(of(&Weighed(some.collect()))) {
            told.push(one);
        }
    }
    let worth = of(all);
    std::array::from_fn(|at| {
        told[at].sort_by(f64::total_cmp);
        let part = |share: f64| told[at][(share * (TIMES - 1) as f64).round() as usize];
        Interval {
            worth: worth[at],
            low: part(0.025),
            high: part(0.975),
        }
    })
}
