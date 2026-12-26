use super::constants::{MAX_CASTS, MAX_SIDE};
use crate::input::Counted;

/// What one fighter did during the step, which its counting effects react to.
#[derive(Clone, Copy, Default)]
pub(crate) struct Events {
    /// Attacks landed on each enemy, and their sum.
    pub attacks: [f64; MAX_SIDE],
    pub swings: f64,
    /// Times on-hit effects were applied again by attacks and by units.
    pub again: [f64; MAX_SIDE],
    /// The same by what went off alone. It fills what counts hits and sets nothing off, or an
    /// effect that strikes on every hit would feed itself.
    pub alone: [f64; MAX_SIDE],
    /// The same by each ability, which counts as one hit even if it applies them in part.
    pub struck: [[f64; MAX_SIDE]; MAX_CASTS],
    /// Casts landed on each enemy, by ability.
    pub casts: [[f64; MAX_SIDE]; MAX_CASTS],
    /// Those that do something to whom they land on, by enemy, and each once however many it got.
    pub hits: [f64; MAX_SIDE],
    pub hitting: f64,
    /// Casts made, by ability, and their sum.
    pub used: [f64; MAX_CASTS],
    pub cast_count: f64,
    /// Whether `struck` holds anything, and how many slots were in use.
    pub striking: bool,
    slots: usize,
}

impl Events {
    /// Forgets everything; only the first `casts` slots can have been written to.
    pub fn clear(&mut self, casts: usize) {
        self.attacks = [0.0; MAX_SIDE];
        self.again = [0.0; MAX_SIDE];
        self.alone = [0.0; MAX_SIDE];
        self.hits = [0.0; MAX_SIDE];
        (self.swings, self.cast_count, self.hitting) = (0.0, 0.0, 0.0);
        let casts = casts.max(self.slots).min(MAX_CASTS);
        self.casts[..casts].fill([0.0; MAX_SIDE]);
        self.used[..casts].fill(0.0);
        if self.striking {
            self.struck[..casts].fill([0.0; MAX_SIDE]);
        }
        (self.slots, self.striking) = (casts, false);
    }

    /// The counted events, by the enemy they landed on.
    pub fn each(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut sum = self.setting_off(counted);
        if counted.attacks {
            sum.iter_mut()
                .zip(self.alone)
                .for_each(|(sum, on)| *sum += on);
        }
        sum
    }

    /// Those of them that can set an effect off.
    pub fn setting_off(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut sum = [0.0; MAX_SIDE];
        let mut add =
            |on: &[f64; MAX_SIDE]| sum.iter_mut().zip(on).for_each(|(sum, on)| *sum += on);
        if counted.attacks {
            add(&self.attacks);
            add(&self.again);
        }
        for c in 0..self.slots {
            if counted.abilities & (1 << c) != 0 {
                add(&self.casts[c]);
            } else if counted.attacks && self.striking {
                // One that counts for itself is not counted once more for its on-hit effects.
                add(&self.struck[c]);
            }
        }
        sum
    }
}
