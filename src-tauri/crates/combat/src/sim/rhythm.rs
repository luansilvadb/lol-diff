//! What is ready when a fight starts. Fights follow one another, so whatever takes longer to come
//! back than the time between two of them is there in only some of them.

/// How long ago what is on a long cooldown may have been spent, by how often each happens.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rhythm {
    /// Share of the fights and the seconds before them.
    gaps: [(f64, f64); 2],
    /// Share of its health someone starts a fight with, unless told.
    pub health: f64,
}

impl Rhythm {
    pub fn every(seconds: f64) -> Self {
        Self {
            gaps: [(1.0, seconds), (0.0, seconds)],
            health: 1.0,
        }
    }

    /// Fights of two kinds: `share` of them come after `one`, the rest after `other`.
    pub fn mixed(share: f64, one: f64, other: f64) -> Self {
        Self {
            gaps: [(share, one), (1.0 - share, other)],
            health: 1.0,
        }
    }

    pub fn worn(self, health: f64) -> Self {
        Self { health, ..self }
    }

    /// Uses expected to be waiting of something that regains `recharge` of one a second and keeps
    /// `stored` at most. Of a single use, the chance of it being ready. It goes on filling at the
    /// same pace during the fight, which is just how fast the others become ready.
    pub fn ready(&self, recharge: f64, stored: f64) -> f64 {
        if recharge <= 0.0 {
            return 0.0;
        }
        let after = |(share, seconds): (f64, f64)| share * (seconds * recharge).min(stored);
        self.gaps.into_iter().map(after).sum()
    }
}
