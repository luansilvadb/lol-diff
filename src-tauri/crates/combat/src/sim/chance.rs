//! From the average fight to the many it stands for: how often someone is dead, and how badly off
//! those who are not.
//!
//! What changes from fight to fight is the damage: someone falls where it is more than all there was
//! to take, the health it came in with and what healing and shields added to it. In 90 decoded
//! matches, groups of people who took a share `m` of all that on average died in `m`^3.5 of the
//! fights: 4 points off on average, against 5 to 7 for shares of the bar alone. Those left without
//! `x` of their bar are the same curve, with `x` less to take.
//!
//! With more people to choose from it also changes who takes it: the same damage falls on one in one
//! fight and on another in the next, so an average share kills more often, and the more so the less
//! it is. If it all went to one person each time, `m` would be the chance itself.

/// Someone leaving a fight with this share of its bar or more has lost nothing by it.
const SAFE: f64 = 0.35;

/// How sharp the curve is for someone alone, and how fast that falls with how many there are to hit.
const SHARP: f64 = 3.5;
const CHOICE: f64 = 0.3;

/// The power of the curve for someone in a team of `people`, in quarters: the facts tell it no
/// better, and two roots cost a fraction of a power, which everyone alive takes at every step.
pub(crate) fn sharpness(people: usize) -> Quarters {
    let sharp = 1.0 + (SHARP - 1.0) * (people.max(1) as f64).powf(-CHOICE);
    Quarters((4.0 * sharp).round() as i32)
}

/// A power counted in quarters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Quarters(i32);

impl Quarters {
    /// `base` to one less than this, for a `base` of 0 or more.
    #[inline]
    fn less_one(self, base: f64) -> f64 {
        // `powi` of a power not known beforehand is as dear as any other here.
        let times = |of: f64, count: i32| (0..count).fold(1.0, |all, _| all * of);
        times(base, self.0 / 4 - 1) * times(base.sqrt().sqrt(), self.0 % 4)
    }
}

/// What the many fights cost someone, for an average share of its bar.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Toll {
    /// Chance of being dead.
    pub dead: f64,
    /// The same plus how close to it the others are: 0 with `SAFE` of the bar or more left, 1 with
    /// nothing.
    pub near: f64,
}

impl Toll {
    /// `share` of the bar is left, of the `pool` there was to lose, on a curve as `sharp`.
    pub fn at(share: f64, pool: f64, sharp: Quarters) -> Self {
        let safe = SAFE / pool;
        if share >= pool && safe < 1.0 {
            return Self::default();
        }
        let missing = (1.0 - share / pool).clamp(0.0, 1.0);
        let dead = missing * sharp.less_one(missing);
        let past_one = 0.25 * f64::from(sharp.0) - 1.0;
        // The mean of the curve over every `x` from SAFE to nothing left.
        let whole = 1.0 - safe;
        let near = if missing < whole {
            dead * (1.0 / sharp.less_one(whole) - 1.0) / (past_one * safe)
        } else {
            (missing - whole + (missing - dead) / past_one) / safe
        };
        Self { dead, near }
    }

    pub fn mix(self, other: Self, part: f64) -> Self {
        let between = |from: f64, to: f64| from + (to - from) * part;
        Self {
            dead: between(self.dead, other.dead),
            near: between(self.near, other.near),
        }
    }
}
