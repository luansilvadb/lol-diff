//! The stacks someone brings into the fight. Those a key farms follow the haste of the items, so no
//! number is read without the stats it goes with: the damage and the thresholds see the same one.

use combat::Stats;

use crate::farmed::Farmed;

#[derive(Clone, Debug, Default)]
pub(crate) struct Stacks {
    /// By the name formulas give them.
    told: Vec<(String, f64)>,
    /// The one of `told` that a key farms: there it is as an ordinary player has it.
    farmed: Option<Farmed>,
}

impl Stacks {
    pub fn new(told: Vec<(String, f64)>) -> Self {
        Self { told, farmed: None }
    }

    /// A figure for `name`, unless there is one already.
    pub fn add(&mut self, name: &str, count: f64) {
        if !self.has(name) {
            self.told.push((name.to_string(), count));
        }
    }

    pub fn farm(&mut self, farmed: Option<Farmed>) {
        self.farmed = farmed;
    }

    pub fn has(&self, name: &str) -> bool {
        self.until_known(name).is_some()
    }

    pub fn farms(&self, name: &str) -> bool {
        self.farmed.as_ref().is_some_and(|farmed| farmed.name == name)
    }

    /// How many there are with these stats.
    pub fn with(&self, name: &str, stats: &Stats, basic_haste: f64) -> Option<f64> {
        if self.farms(name) {
            return Some(self.farmed_with(stats, basic_haste));
        }
        self.until_known(name)
    }

    /// The same of the one a key farms, none where no key farms any.
    pub fn farmed_with(&self, stats: &Stats, basic_haste: f64) -> f64 {
        self.farmed.as_ref().map_or(0.0, |farmed| farmed.count(stats.ability_haste + basic_haste))
    }

    /// Those no key farms, as a rune's, which are needed before the stats are.
    pub fn still(&self, name: &str) -> Option<f64> {
        self.until_known(name).filter(|_| !self.farms(name))
    }

    /// What an ordinary player has, whatever the haste: only for what is translated again once the
    /// stats are known (`Ctx::count`).
    pub fn until_known(&self, name: &str) -> Option<f64> {
        self.told.iter().find(|(known, _)| known == name).map(|(_, count)| *count)
    }
}
