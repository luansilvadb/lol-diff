use crate::sim::constants::MAX_UNITS;
use crate::sim::smooth::Bounds;

/// Larger than any one hit, heal or shield: what multiplies it further on stays a number.
const MOST: f64 = 1.0e9;

/// A formula with everything that cannot change already multiplied in. What is left depends on
/// who receives it and on how the two are doing at that moment.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Amount {
    pub base: f64,
    /// Per point of attack damage gained during the fight.
    pub per_ad: f64,
    pub per_ap: f64,
    pub per_stack: f64,
    /// Times the share of health the user is missing.
    pub own_missing: f64,
    /// Added by receiver: what reads the receiver's unchanging attributes.
    pub fixed: [f64; MAX_UNITS],
    /// Times the share of health the receiver is missing, by receiver.
    pub slope: [f64; MAX_UNITS],
    /// Share of what the same use of the ability dealt.
    pub of_dealt: f64,
    /// Floor and ceiling of an amount that came from a bounded formula.
    pub bounds: Option<(f64, f64)>,
}

/// What the user gained or lost during the fight that formulas react to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Live {
    pub ad: f64,
    pub ap: f64,
    pub stacks: f64,
    pub missing: f64,
}

impl Amount {
    /// The part that is the same for every receiver.
    #[inline]
    pub fn user(&self, live: &Live) -> f64 {
        self.base
            + self.per_ad * live.ad
            + self.per_ap * live.ap
            + self.per_stack * live.stacks
            + self.own_missing * live.missing
    }

    /// The amount on `to`, who is missing `missing` of its health; `user` comes from `user()`.
    #[inline]
    pub fn on(&self, user: f64, to: usize, missing: f64) -> f64 {
        let sum = (user + self.fixed[to] + self.slope[to] * missing).at_least(0.0);
        match self.bounds {
            Some((floor, ceiling)) => sum.at_least(floor).at_most(ceiling),
            None => sum,
        }
        .at_most(MOST)
    }

    /// One receiver-independent value, for the rough figures made before the fight.
    pub fn typical(&self, live: &Live, to: usize) -> f64 {
        self.on(self.user(live), to, 0.25)
    }

    /// The same amount `times` over, bounds included.
    pub fn scaled(&self, times: f64) -> Amount {
        let mut out = Amount::default();
        out.add(self, times);
        out.bounds = self
            .bounds
            .map(|(floor, ceiling)| (floor * times, ceiling * times));
        out
    }

    /// Whether it can never be anything but zero.
    pub fn is_nothing(&self) -> bool {
        let scaling = [
            self.base,
            self.per_ad,
            self.per_ap,
            self.per_stack,
            self.own_missing,
            self.of_dealt,
        ];
        let floor = self.bounds.map_or(0.0, |(floor, _)| floor);
        scaling
            .iter()
            .chain(&self.fixed)
            .chain(&self.slope)
            .all(|&part| part == 0.0)
            && floor <= 0.0
    }

    /// Sums two amounts. Their bounds are lost: a sum of bounded parts has no single bound.
    pub fn add(&mut self, other: &Amount, times: f64) {
        self.bounds = None;
        self.base += other.base * times;
        self.per_ad += other.per_ad * times;
        self.per_ap += other.per_ap * times;
        self.per_stack += other.per_stack * times;
        self.own_missing += other.own_missing * times;
        for i in 0..MAX_UNITS {
            self.fixed[i] += other.fixed[i] * times;
            self.slope[i] += other.slope[i] * times;
        }
        self.of_dealt += other.of_dealt * times;
    }
}
