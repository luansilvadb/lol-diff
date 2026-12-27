//! What stands between damage and health for a while: shields, and heals with nothing to mend yet.
//! Kept by the ally that gave them, so the right one gets the credit.

use super::constants::MAX_SIDE;
use super::smooth::Bounds;
use super::term::Term;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pool {
    pub by: [f64; MAX_SIDE],
}

impl Pool {
    #[inline]
    pub fn total(&self) -> f64 {
        self.by.iter().sum()
    }

    pub fn put(&mut self, more: &[f64; MAX_SIDE]) {
        for (held, more) in self.by.iter_mut().zip(more) {
            *held += more;
        }
    }

    pub fn keep(&mut self, part: f64) {
        self.by.iter_mut().for_each(|held| *held *= part);
    }

    /// Takes up to `damage` off it and returns how much it took, crediting each giver.
    pub fn absorb(&mut self, damage: f64, credit: &mut [f64; MAX_SIDE]) -> f64 {
        let total = self.total();
        let absorbed = damage.min(total);
        if absorbed > 0.0 {
            let part = absorbed / total;
            for (held, credit) in self.by.iter_mut().zip(credit) {
                let taken = *held * part;
                *held -= taken;
                *credit += taken;
            }
        }
        absorbed
    }
}

/// What someone was given of what lasts: how much by each giver, that times its seconds, and by how
/// many uses.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Given {
    pub by: Pool,
    pub weight: f64,
    pub times: f64,
}

impl Given {
    pub fn add(&mut self, from: usize, amount: f64, seconds: f64, times: f64) {
        self.by.by[from] += amount;
        self.weight += amount * seconds;
        self.times += times;
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Shields {
    pool: Pool,
    term: Term,
    /// Share of the step they are there for.
    share: f64,
}

impl Shields {
    pub fn total(&self) -> f64 {
        self.pool.total()
    }

    /// Leaves `part` of each.
    pub fn keep(&mut self, part: f64) {
        self.pool.keep(part);
    }

    /// Takes off the `damage` of a step of `dt` what falls while they are there, those of `new`
    /// included, as far as they go.
    pub fn stand(
        &mut self,
        new: &Given,
        damage: f64,
        dt: f64,
        credit: &mut [f64; MAX_SIDE],
    ) -> f64 {
        if self.term.uses <= 0.0 && new.times <= 0.0 {
            return 0.0;
        }
        let stood = self.term.pass(self.pool.total(), new, dt);
        self.pool.put(&new.by.by);
        self.share = stood.share;
        let taken = self.absorb(damage, credit);
        if stood.stays < 1.0 {
            self.pool.keep(stood.stays);
        }
        taken
    }

    /// Of more `damage` in the same step.
    pub fn absorb(&mut self, damage: f64, credit: &mut [f64; MAX_SIDE]) -> f64 {
        self.pool.absorb(damage * self.share, credit)
    }

    /// What came up by itself during the step, `times` over, and is there for `seconds` after it.
    pub fn come(&mut self, new: &Pool, times: f64, seconds: f64) {
        let up = Term {
            uses: times,
            left: seconds,
            spread: 0.0,
        };
        self.term.join(&up);
        self.pool.put(&new.by);
        self.share = (self.share + times).at_most(1.0);
    }

    /// `more` of what stands for `seconds` since it was last fed, by `flow` this time.
    pub fn feed(&mut self, more: &Pool, flow: f64, seconds: f64) {
        let (term, part) = (&mut self.term, flow / (self.pool.total() + flow));
        term.uses += part * (1.0 - term.uses).at_least(0.0);
        term.left += part * (seconds - term.left);
        term.spread *= 1.0 - part;
        self.pool.put(&more.by);
    }
}
