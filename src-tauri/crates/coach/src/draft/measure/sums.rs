//! What each of many parts is worth, when all that is known is what they came to together in each
//! match: least squares, each part pulled towards nothing.

use super::super::strength::Measured;

/// Rounds over all the parts, for the ones that never settle.
const ROUNDS: usize = 200;
/// Of the usual distance of a match from its guess: a round that moves no part by more than this
/// is the last one.
const STILL: f64 = 1e-6;

#[derive(Default)]
pub(super) struct Sums {
    /// By part: the matches it is in, and how much of it there is in each.
    parts: Vec<Vec<(u32, f32)>>,
    told: Vec<f64>,
    weights: Vec<f64>,
}

pub(super) struct Solved {
    pub worth: Vec<f64>,
    /// By part, the weight of its matches and the sum of its squares.
    pub seen: Vec<[f64; 2]>,
    /// What the parts leave unexplained of each match, in the order they were added.
    pub left: Vec<f64>,
    /// How far a match usually is from what its parts say.
    pub spread: f64,
}

/// Half the interval around what is told by matches of this weight. The pull counts as matches
/// that say nothing: with few real ones, what is not known is how unusual the part is.
pub(super) fn margin(spread: f64, [weight, squares]: [f64; 2], pull: f64) -> f64 {
    1.96 * spread * (squares + pull).sqrt() / (weight + pull)
}

impl Solved {
    pub fn measured(&self, part: usize, pull: f64) -> Measured {
        Measured {
            worth: self.worth[part],
            margin: margin(self.spread, self.seen[part], pull),
        }
    }
}

impl Sums {
    pub fn new(parts: usize) -> Sums {
        let parts = vec![Vec::new(); parts];
        Sums {
            parts,
            ..Sums::default()
        }
    }

    /// One match: what it came to, and how much of each part is in it.
    pub fn add(&mut self, weight: f64, told: f64, parts: impl IntoIterator<Item = (usize, f64)>) {
        let at = self.told.len() as u32;
        self.told.push(told);
        self.weights.push(weight);
        for (part, much) in parts {
            self.parts[part].push((at, much as f32));
        }
    }

    fn spread(&self, left: &[f64]) -> f64 {
        let all = left.iter().zip(&self.weights);
        let sum: f64 = all.map(|(left, weight)| weight * left * left).sum();
        (sum / self.weights.iter().sum::<f64>().max(f64::MIN_POSITIVE)).sqrt()
    }

    fn seen(&self, entries: &[(u32, f32)]) -> [f64; 2] {
        entries
            .iter()
            .fold([0.0, 0.0], |[sum, squares], &(at, much)| {
                let weight = self.weights[at as usize];
                let much = f64::from(much).powi(2);
                [sum + weight * much, squares + weight * weight * much]
            })
    }

    /// `pull`: how many matches that say nothing each part starts with.
    pub fn solve(&self, pull: impl Fn(usize) -> f64) -> Solved {
        let seen: Vec<[f64; 2]> = self.parts.iter().map(|one| self.seen(one)).collect();
        let mut worth = vec![0.0; self.parts.len()];
        let mut left = self.told.clone();
        let still = STILL * self.spread(&left);
        for _ in 0..ROUNDS {
            let mut moved: f64 = 0.0;
            for (part, entries) in self.parts.iter().enumerate() {
                let towards = entries.iter().map(|&(at, much)| {
                    let at = at as usize;
                    self.weights[at] * f64::from(much) * left[at]
                });
                let whole = seen[part][0] + pull(part);
                if whole <= 0.0 {
                    continue;
                }
                let next = (towards.sum::<f64>() + worth[part] * seen[part][0]) / whole;
                let step = next - worth[part];
                for &(at, much) in entries {
                    left[at as usize] -= step * f64::from(much);
                }
                worth[part] = next;
                moved = moved.max(step.abs());
            }
            if moved < still {
                break;
            }
        }
        Solved {
            spread: self.spread(&left),
            worth,
            seen,
            left,
        }
    }
}
