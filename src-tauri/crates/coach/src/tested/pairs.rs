//! Which of the things tried with a champion do not go together: whoever makes one of the choices
//! leaves the other out. Each is asked about on its own everywhere else, and a champion played in
//! two ways would get half a build of each.

use std::collections::BTreeMap;

use super::table::Enough;

/// The matches of a champion in a lane and how many of them had each thing and each two of them,
/// under `champion|LANE` and then by name: `n` is all of them, `i3006` an item, `k8008` a keystone,
/// `s1` the first of the basic abilities finished before the others, and `i3006+k8008` both. Two
/// that are not there never met.
pub type Together = BTreeMap<String, BTreeMap<String, u32>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Thing {
    Item(u32),
    Keystone(u32),
    /// The basic ability finished first, from 1.
    First(u32),
}

impl Thing {
    fn name(self) -> String {
        match self {
            Thing::Item(id) => format!("i{id}"),
            Thing::Keystone(id) => format!("k{id}"),
            Thing::First(key) => format!("s{key}"),
        }
    }
}

/// How likely it is to see `found` matches or fewer where chance brings `expected`.
fn chance(found: u32, expected: f64) -> f64 {
    let mut term = (-expected).exp();
    let mut sum = term;
    for more in 1..=found {
        term *= expected / f64::from(more);
        sum += term;
    }
    sum
}

/// What was counted in one lane of a champion.
pub(super) struct Met<'c>(pub &'c BTreeMap<String, u32>);

impl Met<'_> {
    fn named(&self, name: &str) -> u32 {
        self.0.get(name).copied().unwrap_or(0)
    }

    /// All that were counted.
    pub fn matches(&self) -> u32 {
        self.named("n")
    }

    pub fn times(&self, one: Thing) -> u32 {
        self.named(&one.name())
    }

    pub fn both(&self, one: Thing, other: Thing) -> u32 {
        let [one, other] = [one.name(), other.name()];
        let there = self.0.get(&format!("{one}+{other}"));
        there.map_or_else(|| self.named(&format!("{other}+{one}")), |&times| times)
    }

    /// Whether hardly anybody chose both: they met in far less matches than chance alone brings
    /// together, and in so few that it is no accident. One rule for the common and for the rare: of
    /// two things that would only meet in five matches, none at all is proof enough.
    pub fn apart(&self, one: Thing, other: Thing, enough: &Enough) -> bool {
        let of = |thing: Thing| f64::from(self.times(thing));
        let expected = of(one) * of(other) / f64::from(self.matches().max(1));
        let found = self.both(one, other);
        100.0 * f64::from(found) < enough.together * expected
            && 100.0 * chance(found, expected) < enough.chance
    }

    /// Whether `one` was tried by those who chose `with`, by the measure that tells what was tried
    /// with a champion.
    pub fn tried_with(&self, with: Thing, one: Thing, enough: &Enough) -> bool {
        enough.often(self.both(with, one), self.times(with))
    }
}
