//! How much work a recommendation may take.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Threads asking the judge. The answer does not depend on it.
    pub threads: usize,
    /// Judge calls a search aims to stay under: it narrows as it gets close.
    pub budget: usize,
    /// Finished items that go into the search after the cut by individual gain.
    pub candidates: usize,
    pub boots_candidates: usize,
    /// Paths of the search that are valued again in full and polished.
    pub finalists: usize,
    /// Small changes to a path valued in full each time it is polished: those a cheaper look
    /// likes best.
    pub changes: usize,
}

impl Default for Config {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        Config {
            threads: cores.min(8),
            budget: 6000,
            candidates: 18,
            boots_candidates: 3,
            finalists: 8,
            changes: 12,
        }
    }
}
