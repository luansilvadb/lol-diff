//! What is put on someone during a step only shows from the next one on, for everyone acts on the
//! same picture. In a crowd, where most states are over sooner than a step, that is a whole step
//! late. So each step is lent what should come during it, going by the last one, and gives it back
//! at its end.

use super::board::Board;
use super::roster::Roster;
use super::smooth::Bounds;

/// The seconds left of `N` states, or as many amounts of what does not run out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Timers<const N: usize> {
    pub left: [f64; N],
    /// What came during the last step, and what this one was lent for it.
    came: [f64; N],
    lent: [f64; N],
    /// Whether there ever was any: most fighters never get most of them.
    used: bool,
}

impl<const N: usize> Default for Timers<N> {
    fn default() -> Self {
        let (left, came, lent) = ([0.0; N], [0.0; N], [0.0; N]);
        let used = false;
        Self {
            left,
            came,
            lent,
            used,
        }
    }
}

impl<const N: usize> Timers<N> {
    #[inline]
    pub fn put(&mut self, n: usize, more: f64) {
        self.left[n] += more;
        self.came[n] += more;
        self.used |= more != 0.0;
    }

    #[inline]
    pub fn put_all(&mut self, more: &[f64; N]) {
        if more.iter().all(|more| *more == 0.0) {
            return;
        }
        for n in 0..N {
            self.left[n] += more[n];
            self.came[n] += more[n];
        }
        self.used = true;
    }

    /// For what does not go on: `seconds` from now, if it had fewer left.
    pub fn at_least(&mut self, n: usize, seconds: f64) {
        self.left[n] = self.left[n].max(seconds);
        self.used = true;
    }

    #[inline]
    pub fn lend(&mut self, part: f64) {
        if !self.used {
            return;
        }
        for n in 0..N {
            self.lent[n] = part * self.came[n];
            self.left[n] += self.lent[n];
        }
        self.came = [0.0; N];
    }

    /// Lets `dt` seconds go by and takes back what was lent. What never came is owed by the next
    /// that does.
    #[inline]
    pub fn pass(&mut self, dt: f64) {
        if !self.used {
            return;
        }
        for (left, lent) in self.left.iter_mut().zip(self.lent) {
            *left = (*left - dt).at_least(left.at_most(0.0)) - lent;
        }
    }
}

impl Board {
    /// Lends a step of `dt` seconds what should come during it.
    pub fn lend(&mut self, roster: &Roster, dt: f64) {
        let longer = dt / self.last;
        (self.last, self.longer) = (dt, longer);
        // In a duel a state outlasts the step it was put in, and its key is not back in the next.
        // The more people, the shorter it is next to a step and the steadier what comes.
        let whole = longer * (1.0 - roster.stretch.powi(-2));
        // Of what only piles up, half of what comes in a step is there on average over it.
        let half = 0.5 * longer;
        for state in self.state.iter_mut().take(roster.units.len()) {
            state.holds.lend(whole);
            state.kinds.lend(whole);
            state.veil.cast.lend(whole);
            state.shred.lend(half);
        }
        self.mods.lend(whole, half);
    }
}
