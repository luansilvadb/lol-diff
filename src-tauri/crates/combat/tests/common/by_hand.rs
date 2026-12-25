//! What a fight costs, done by hand: the measure as the README tells it, away from the lanes.

/// Chance of being dead after losing this part of all there was to lose.
pub fn dead(missing: f64) -> f64 {
    missing.powf(3.5)
}

/// How close to dead that leaves it, the dead included, when there were `pool` bars to lose: from a
/// third of the bar left down to nothing.
pub fn near(missing: f64, pool: f64) -> f64 {
    let slices = 200;
    let left_with = |n: i32| {
        let left = 0.35 * (f64::from(n) + 0.5) / f64::from(slices) / pool;
        dead((missing / (1.0 - left)).min(1.0))
    };
    (0..slices).map(left_with).sum::<f64>() / f64::from(slices)
}

/// What losing this part of a full bar costs, in deaths: a close call is up to 0.9 of one.
pub fn cost(missing: f64) -> f64 {
    0.1 * dead(missing) + 0.9 * near(missing, 1.0)
}

/// The margin of a duel at 20 s a death, from what each is missing at each part of it.
pub fn between(mine: impl Fn(f64) -> f64, theirs: impl Fn(f64) -> f64) -> f64 {
    let slices = 2000;
    let slice = |n: i32| {
        let at = |n: i32| f64::from(n) / f64::from(slices);
        let [(a, b), (c, d)] = [at(n), at(n + 1)].map(|t| (mine(t), theirs(t)));
        let up = |one: f64, two: f64| 1.0 - 0.5 * (dead(one) + dead(two));
        (cost(d) - cost(b)) * up(a, c) - (cost(c) - cost(a)) * up(b, d)
    };
    20.0 * (0..slices).map(slice).sum::<f64>()
}
