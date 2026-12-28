//! What is still more than chance when many things are looked at at once, and how the tables tell
//! it apart from what is not answered.

use super::excess::{noise, Excess, Excesses};

/// Of what is told apart from chance, the part that may be chance all the same.
const FALSE: f64 = 0.05;

/// The chance of going at least `z` standard errors away from nothing, either way: the fit of the
/// complementary error function of Numerical Recipes, as the standard library has none.
fn chance(z: f64) -> f64 {
    const TERMS: [f64; 10] = [
        -1.265_512_23,
        1.000_023_68,
        0.374_091_96,
        0.096_784_18,
        -0.186_288_06,
        0.278_868_07,
        -1.135_203_98,
        1.488_515_87,
        -0.822_152_23,
        0.170_872_77,
    ];
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.5 * x);
    let sum = TERMS.iter().rev().fold(0.0, |sum, term| sum * t + term);
    t * (sum - x * x).exp()
}

/// Which of these deviations, each in standard errors, hold once all of them are counted
/// (Benjamini-Hochberg).
pub fn surviving(z: &[f64]) -> Vec<bool> {
    let p: Vec<f64> = z.iter().map(|&z| chance(z)).collect();
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&a, &b| p[a].total_cmp(&p[b]));
    let step = FALSE / p.len().max(1) as f64;
    let mut ranked = order.iter().enumerate();
    let last = ranked.rposition(|(rank, &at)| p[at] <= step * (rank + 1) as f64);
    let mut out = vec![false; p.len()];
    for &at in order.iter().take(last.map_or(0, |last| last + 1)) {
        out[at] = true;
    }
    out
}

/// Marks what is further out than the doubts of both sides explain, all of them counted.
pub(super) fn mark(things: &mut [Excess], doubts: &[f64], rate: f64) {
    let out = |(one, &doubt): (&Excess, &f64)| {
        let chance = (noise(one) + (rate * doubt / 1.96).powi(2)).sqrt();
        if one.wins.known && chance > 0.0 {
            (one.said * rate - one.wins.mean) / chance
        } else {
            0.0
        }
    };
    let z: Vec<f64> = things.iter().zip(doubts).map(out).collect();
    let held = things.iter_mut().zip(surviving(&z));
    held.for_each(|(one, holds)| one.holds = holds);
}

impl Excesses {
    /// The things of one of the two tables, `too_much` or too little: every one that holds, and then
    /// those without an answer while there are `rows` left.
    pub fn listed(&self, too_much: bool, rows: usize) -> Vec<&Excess> {
        let there = |one: &&Excess| {
            let over = if too_much { one.over } else { -one.over };
            over > 0.0
        };
        let mut all: Vec<&Excess> = self.things.iter().filter(there).collect();
        if !too_much {
            all.reverse();
        }
        all.sort_by_key(|one| !one.holds);
        let held = all.iter().filter(|one| one.holds).count();
        all.truncate(rows.max(held));
        all
    }
}
