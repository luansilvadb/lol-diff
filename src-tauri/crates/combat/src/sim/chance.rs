//! From the average fight to the many it stands for: how often someone is dead, and how badly off
//! those who are not.
//!
//! What changes from fight to fight is the damage: someone falls where it is more than all there was
//! to take, the health it came in with and what healing and shields added to it. In 90 decoded
//! matches, groups of people who took a share `m` of all that on average died in `m`^3.5 of the
//! fights: 4 points off on average, against 5 to 7 for shares of the bar alone. Those left without
//! `x` of their bar are the same curve, with `x` less to take.

/// Someone leaving a fight with this share of its bar or more has lost nothing by it.
const SAFE: f64 = 0.35;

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
    /// `share` of the bar is left, of the `pool` there was to lose.
    pub fn at(share: f64, pool: f64) -> Self {
        let safe = SAFE / pool;
        if share >= pool && safe < 1.0 {
            return Self::default();
        }
        let missing = (1.0 - share / pool).clamp(0.0, 1.0);
        let dead = missing * missing * missing * missing.sqrt();
        // The mean of the curve over every `x` from SAFE to nothing left.
        let whole = 1.0 - safe;
        let near = if missing < whole {
            dead * (1.0 / (whole * whole * whole.sqrt()) - 1.0) / (2.5 * safe)
        } else {
            (missing - whole + (missing - dead) / 2.5) / safe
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
