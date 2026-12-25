use super::constants::{MAX_CASTS, MAX_SIDE};
use crate::input::Counted;

/// What one fighter did during the step, which its counting effects react to.
#[derive(Clone, Copy, Default)]
pub(crate) struct Events {
    /// Attacks landed on each enemy, and their sum.
    pub attacks: [f64; MAX_SIDE],
    pub swings: f64,
    /// Casts landed on each enemy, by ability.
    pub casts: [[f64; MAX_SIDE]; MAX_CASTS],
    /// Casts made, by ability, and their sum.
    pub used: [f64; MAX_CASTS],
    pub cast_count: f64,
    /// Seconds the casting took from the step.
    pub spent: f64,
}

impl Events {
    /// The counted events that landed on enemy `k`.
    pub fn on(&self, counted: Counted, k: usize) -> f64 {
        let mut sum = if counted.attacks {
            self.attacks[k]
        } else {
            0.0
        };
        let mut mask = counted.abilities & ((1 << MAX_CASTS) - 1);
        while mask != 0 {
            sum += self.casts[mask.trailing_zeros() as usize][k];
            mask &= mask - 1;
        }
        sum
    }

    pub fn each(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut out = [0.0; MAX_SIDE];
        for (k, slot) in out.iter_mut().enumerate() {
            *slot = self.on(counted, k);
        }
        out
    }
}
