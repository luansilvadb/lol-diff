use super::constants::MAX_SIDE;

/// What changes on a fighter from step to step (abilities and effects keep their own memory).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub health: f64,
    pub mana: f64,
    /// Shields that take any damage, and shields that only take magic damage.
    pub shields: Pool,
    pub wards: Pool,
    /// Healing received and not yet needed.
    pub mending: Pool,
    /// Shields up since before the fight, which do not fade: any damage, and magic only.
    pub barrier: f64,
    pub magic_barrier: f64,
    pub stun: f64,
    pub root: f64,
    pub silence: f64,
    pub disarm: f64,
    pub slow_left: f64,
    pub slow_share: f64,
    pub wounded_left: f64,
    /// Seconds left of each `StateKind`, by its position.
    pub kinds: [f64; 6],
    /// Enemy abilities the spell shield can still cancel.
    pub spell_shield: f64,
    /// Shred stacks each enemy put here.
    pub shred: [f64; MAX_SIDE],
}

/// Shields by the ally that gave them, so the right one gets the credit, all ending together.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pool {
    pub by: [f64; MAX_SIDE],
    pub left: f64,
}

impl Pool {
    #[inline]
    pub fn total(&self) -> f64 {
        self.by.iter().sum()
    }

    /// Adds shields that last `seconds`, by giver.
    pub fn add(&mut self, amounts: &[f64; MAX_SIDE], seconds: f64) {
        let held = self.total();
        let new: f64 = amounts.iter().sum();
        if new <= 0.0 {
            return;
        }
        self.left = (self.left * held + seconds * new) / (held + new);
        for (shield, amount) in self.by.iter_mut().zip(amounts) {
            *shield += amount;
        }
    }

    /// Shields fade evenly and are gone when their time ends.
    pub fn fade(&mut self, dt: f64) {
        if self.left <= 0.0 {
            return;
        }
        let kept = if self.left > dt {
            1.0 - dt / self.left
        } else {
            0.0
        };
        self.by.iter_mut().for_each(|shield| *shield *= kept);
        self.left = (self.left - dt).max(0.0);
    }

    /// Takes up to `damage` off the shields and returns how much it took, crediting each giver.
    pub fn absorb(&mut self, damage: f64, credit: &mut [f64]) -> f64 {
        let total = self.total();
        let absorbed = damage.min(total);
        if absorbed > 0.0 {
            for (slot, shield) in self.by.iter_mut().enumerate() {
                let part = absorbed * *shield / total;
                if part > 0.0 {
                    *shield = (*shield - part).max(0.0);
                    credit[slot] += part;
                }
            }
        }
        absorbed
    }
}
