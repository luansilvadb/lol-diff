//! The chance of an outcome as a curve over a few figures, fitted to what happened. Swapping the
//! two sides turns every figure around and must turn the chance around too, so nothing is added to
//! them: with nothing known, it is one half.

/// The curve from any figure to a chance.
pub(super) fn chance(score: f64) -> f64 {
    1.0 / (1.0 + (-score).exp())
}

/// Pulls every weight to 0 a little, or a figure that tells the two sides apart without fail
/// would ask for a weight without end.
const PULL: f64 = 1e-3;
const STEPS: usize = 25;

/// Solves `a x = b`; whatever `a` says nothing about stays 0.
pub(crate) fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    for at in 0..N {
        let largest = (at..N).max_by(|&i, &j| a[i][at].abs().total_cmp(&a[j][at].abs()));
        let from = largest.unwrap_or(at);
        // Of rows that all have nothing here none is taken: it would lose what it says of others.
        if a[from][at].abs() < 1e-12 {
            continue;
        }
        a.swap(at, from);
        b.swap(at, from);
        for row in at + 1..N {
            let share = a[row][at] / a[at][at];
            for column in at..N {
                a[row][column] -= share * a[at][column];
            }
            b[row] -= share * b[at];
        }
    }
    let mut x = [0.0; N];
    for at in (0..N).rev() {
        let known: f64 = (at + 1..N).map(|other| a[at][other] * x[other]).sum();
        if a[at][at].abs() >= 1e-12 {
            x[at] = (b[at] - known) / a[at][at];
        }
    }
    x
}

pub(super) fn score<const N: usize>(weights: &[f64; N], figures: &[f64; N]) -> f64 {
    weights.iter().zip(figures).map(|(w, f)| w * f).sum()
}

/// How sharply what happened gets less likely as the weights move away from where they are.
pub(super) fn curve<const N: usize>(weights: &[f64; N], all: &[([f64; N], bool)]) -> [[f64; N]; N] {
    let mut bend = [[0.0; N]; N];
    for (at, row) in bend.iter_mut().enumerate() {
        row[at] = PULL;
    }
    for (figures, _) in all {
        let said = chance(score(weights, figures));
        for (row, one) in bend.iter_mut().zip(figures) {
            for (sum, other) in row.iter_mut().zip(figures) {
                *sum += said * (1.0 - said) * one * other;
            }
        }
    }
    bend
}

/// The weights of the figures that make what happened most likely (Newton's steps, which for this
/// curve cannot get lost).
pub(super) fn fit<const N: usize>(all: &[([f64; N], bool)]) -> [f64; N] {
    let mut weights = [0.0; N];
    for _ in 0..STEPS {
        let mut slope = weights.map(|w| -PULL * w);
        for (figures, won) in all {
            let off = f64::from(u8::from(*won)) - chance(score(&weights, figures));
            for (slope, figure) in slope.iter_mut().zip(figures) {
                *slope += off * figure;
            }
        }
        let step = solve(curve(&weights, all), slope);
        for (weight, step) in weights.iter_mut().zip(step) {
            *weight += step;
        }
        if step.iter().all(|step| step.abs() < 1e-9) {
            break;
        }
    }
    weights
}

/// The weights that leave least of `value` over, in squares.
pub(super) fn level<const N: usize>(all: &[([f64; N], f64)]) -> [f64; N] {
    let mut sums = [0.0; N];
    let mut squares = [[0.0; N]; N];
    for (at, row) in squares.iter_mut().enumerate() {
        row[at] = PULL;
    }
    for (figures, value) in all {
        for i in 0..N {
            sums[i] += value * figures[i];
            for j in 0..N {
                squares[i][j] += figures[i] * figures[j];
            }
        }
    }
    solve(squares, sums)
}
