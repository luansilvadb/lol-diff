//! What is left of a fight once gold, levels and numbers are taken out of it.

use super::bout::Bout;
use super::fit::{level, score};
use super::groups::{size, SIZES};
use super::models::{figures, Judged};

/// What each fight comes to beyond gold, levels and numbers, real and simulated, for side 0.
pub(super) fn beyond(bouts: &[Bout], said: &[Judged]) -> Vec<[f64; 2]> {
    let mut out = vec![[0.0; 2]; bouts.len()];
    for one in 0..SIZES.len() {
        let here: Vec<usize> = (0..bouts.len())
            .filter(|&at| size(&bouts[at]) == one)
            .collect();
        for which in [0, 1] {
            let told = |at: usize| match which {
                0 => f64::from(u8::from(bouts[at].won())) - 0.5,
                _ => said[at].simulator - 0.5,
            };
            let rows: Vec<_> = here
                .iter()
                .map(|&at| (figures(&bouts[at]), told(at)))
                .collect();
            let weights = level(&rows);
            for (&at, (figures, value)) in here.iter().zip(&rows) {
                out[at][which] = value - score(&weights, figures);
            }
        }
    }
    out
}
