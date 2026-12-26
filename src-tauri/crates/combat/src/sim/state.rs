use super::constants::MAX_SIDE;
use super::guard::Guard;
use super::memory::Burning;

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
    pub kinds: [f64; 8],
    /// Enemy abilities the spell shield can still cancel.
    pub spell_shield: f64,
    /// The same from a shield that was cast and runs out.
    pub veil: f64,
    pub veil_left: f64,
    /// Shred stacks each enemy put here.
    pub shred: [f64; MAX_SIDE],
    /// The part of `stun` that tenacity and most cleanses leave alone, and no dashes.
    pub airborne: f64,
    pub ground: f64,
    /// Bonus health held right now, on top of the sheet's.
    pub extra: f64,
    /// Damage still to be taken, put off by a defense.
    pub deferred: Burning,
    /// What makes the next hits on it do less.
    pub guard: Guard,
    /// Health lost per second over the last step, net of healing.
    pub losing: f64,
    /// What was taken during the last step.
    pub felt: Felt,
    /// Seconds of attacking that casting still has to take, and swings owed to the next step.
    pub busy: f64,
    pub extra_swings: f64,
    /// Seconds of casting that are left of the long casts begun.
    pub casting: Burning,
    /// In how many of the fights it still stands, once something that would have kept it up was not
    /// ready in the others. `health` is the mean over all of them.
    pub up: f64,
    /// Of the deaths of the moment it could no longer die, the share that nothing put off.
    pub unspared: f64,
    /// In how many of the fights the stasis it is in was not ready, and it is still there.
    pub stayed: f64,
    /// The part of `health` that is in stasis in the other fights, which what lands on the ones
    /// who stayed must not touch.
    pub shelter: f64,
    /// Seconds it acted for after leaving the fight part of the way through a step, given back by
    /// staying idle once it returns.
    pub owed: f64,
    /// How surely it has given or taken a blow, and the seconds since the first.
    pub begun: f64,
    pub engaged: f64,
    /// All there was to lose so far, in bars: what it came in with, what it got back and the damage
    /// its shields took.
    pub pool: f64,
}

impl State {
    /// Over the fights in which it is there to be seen: its health in each of them, out of the
    /// whole bar of `max`.
    pub fn standing_share(&self, health: f64, max: f64) -> f64 {
        let among = if self.shelter > 0.0 { self.stayed } else { 1.0 };
        (health - self.shelter) / (max * self.up * among).max(1.0e-9)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Felt {
    pub damage: f64,
    pub magic: f64,
    pub attacks: f64,
    /// How many shields it gained.
    pub shielded: f64,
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
