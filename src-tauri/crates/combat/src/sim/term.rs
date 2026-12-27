//! How long what was put on someone stands, when it came a few uses at a time.

use super::pool::Given;
use super::smooth::Bounds;

/// How many uses of something are up, for how much longer on average, and over how long they run
/// out one after the other: what came out over a while also runs out over one.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Term {
    pub uses: f64,
    pub left: f64,
    pub spread: f64,
}

/// What became during a step of something that lasts.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Stood {
    /// Share of the step in which it was there.
    pub share: f64,
    /// Share of it that is still there at the end.
    pub stays: f64,
}

impl Term {
    /// Lets `dt` seconds go by.
    #[inline]
    fn run(&mut self, dt: f64) -> Stood {
        let first = self.left - 0.5 * self.spread - dt;
        if first >= 0.0 {
            self.left -= dt;
            return Stood {
                share: self.uses,
                stays: 1.0,
            };
        }
        let last = (first + self.spread).at_least(0.0);
        let stays = if last > 0.0 { last / self.spread } else { 0.0 };
        let before = self.uses * self.left;
        *self = Self {
            uses: self.uses * stays,
            left: 0.5 * last,
            spread: last,
        };
        // What went of their time is what they stood for.
        let stood = before - self.uses * self.left;
        Stood {
            share: stood / dt,
            stays,
        }
    }

    /// Lets a step of `dt` go by in which `new` came evenly, to what was good for `held`.
    #[inline]
    pub fn pass(&mut self, held: f64, new: &Given, dt: f64) -> Stood {
        let (stood, more) = (self.run(dt), new.by.total());
        if more <= 0.0 {
            return Stood {
                share: stood.share.at_most(1.0),
                ..stood
            };
        }
        // As if they had all been there, but for the half of the step each took to come.
        let mut fresh = Self {
            uses: new.times,
            left: new.weight / more + 0.5 * dt,
            spread: dt,
        };
        let came = fresh.run(dt);
        self.join(&fresh);
        Stood {
            share: (stood.share + came.share - 0.5 * new.times).at_most(1.0),
            stays: (held * stood.stays + more * came.stays) / (held + more),
        }
    }

    /// Puts `others` with them.
    pub fn join(&mut self, others: &Self) {
        if others.uses <= 0.0 {
            return;
        }
        let part = others.uses / (self.uses + others.uses);
        let (own, apart) = (1.0 - part, others.left - self.left);
        // As even a spread as has the same variance.
        let wide = own * self.spread * self.spread
            + part * (others.spread * others.spread + 12.0 * own * apart * apart);
        self.uses += others.uses;
        self.left += part * apart;
        self.spread = wide.sqrt().at_most(2.0 * self.left);
    }
}
