//! What a key takes from the reserve: more the more it was just used, and some of it only once.

use super::smooth::Bounds;
use crate::model::cast::Cast;

/// How far past the most anyone pays a use fades out instead of stopping at once, as a share of it.
const FADES_OVER: f64 = 0.25;
/// What adding up the slices of a use may leave it short of a whole one.
const ROUNDING: f64 = 1.0e-6;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tab {
    /// Uses made since the last wait long enough to bring the cost back.
    streak: f64,
    /// Seconds since the last of them.
    idle: f64,
    /// Uses made in the whole fight, up to the one that pays what is paid once.
    opened: f64,
}

impl Tab {
    pub fn pass(&mut self, cast: &Cast, seconds: f64) {
        self.idle += seconds;
        if cast.growth.is_some_and(|growth| self.idle > growth.lasts) {
            self.streak = 0.0;
        }
    }

    /// How much of the next use whoever plays it is willing to pay for. The first is always made.
    pub fn willing(&self, cast: &Cast) -> f64 {
        let made = (self.streak + ROUNDING).floor();
        match cast.growth {
            Some(growth) if growth.ceiling > 0.0 && made >= 1.0 => {
                let over = price(cast, made) - growth.ceiling;
                (1.0 - over / (FADES_OVER * growth.ceiling)).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    /// One use has one price, over however many steps it comes out.
    pub fn owed(&self, cast: &Cast, uses: f64) -> f64 {
        let first = uses.at_most((1.0 - self.opened).at_least(0.0));
        let once = cast.mana_first * first;
        if cast.growth.is_none() {
            return once + cast.mana_cost * uses;
        }
        let (mut from, to, mut owed) = (self.streak, self.streak + uses, once);
        while from < to {
            let made = from.floor();
            let next = (made + 1.0).at_most(to);
            owed += price(cast, made) * (next - from);
            from = next;
        }
        owed
    }

    pub fn spent(&mut self, uses: f64) {
        self.streak += uses;
        self.opened += uses;
        self.idle = 0.0;
    }
}

/// What a use costs after `made` others.
fn price(cast: &Cast, made: f64) -> f64 {
    cast.growth.map_or(cast.mana_cost, |growth| {
        let made = made.at_most(growth.most);
        cast.mana_cost * growth.factor.powf(made) + growth.step * made
    })
}
