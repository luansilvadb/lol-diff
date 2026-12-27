use super::Bonus;

/// Stacks a fighter gains by what it does, up to `max`: `Effect::Stacking` for what also counts hits,
/// runs out or gives more at its most. Zeros do nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Stacks {
    pub per_attack: f64,
    /// For an ability that hits someone, however many it hits, and for one used at all.
    pub per_hit: f64,
    pub per_cast: f64,
    /// The only abilities whose uses `per_cast` is for; 0 for all of them.
    pub abilities: u16,
    pub per_second: f64,
    pub max: f64,
    /// All of them go once none was gained for this long; 0 keeps them until the fight is over.
    pub seconds: f64,
    pub each: Bonus,
    /// Only while they are at their most.
    pub at_max: Bonus,
}
