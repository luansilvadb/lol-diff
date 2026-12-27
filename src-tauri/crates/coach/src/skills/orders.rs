//! Every way of spending the points still to come, and the plain ones among them: a start, and
//! then one key after the other.

use std::collections::{BTreeMap, BTreeSet};

use super::rules::{raised, rank, Ranks, Rules, POINTS};

/// Points that make a start: enough to have one in each key.
pub(super) const START: usize = 3;
/// With this many ways of standing at some level, only plain orders are looked at: somebody with
/// four basic abilities has thousands, and nobody could follow them.
const MOST: usize = 45;

/// The points still to be spent, from ranks somebody has.
#[derive(Clone, Debug)]
pub(crate) struct Course {
    pub rules: Rules,
    pub from: Ranks,
    /// The level each point is spent at: those not spent yet, all at once, then one a level.
    pub levels: Vec<u8>,
}

impl Course {
    pub fn new(rules: Rules, ranks: Ranks, level: u8) -> Course {
        let level = level.clamp(1, POINTS);
        let from = rules.settled(ranks, level);
        let left = level.saturating_sub(rules.spent(from));
        let now = std::iter::repeat_n(level, usize::from(left));
        Course {
            rules,
            from,
            levels: now.chain(level + 1..=POINTS).collect(),
        }
    }

    /// How many of the points still to come are of the start. Later than that it is over, and what
    /// comes next is a matter of which key is first.
    pub fn start(&self) -> usize {
        let early = |&level: &u8| level <= START as u8;
        let spent = usize::from(self.rules.spent(self.from));
        match self.levels.first().is_some_and(early) {
            true => START.saturating_sub(spent),
            false => 0,
        }
    }

    /// The level the point numbered `at` is spent at.
    pub fn level(&self, at: usize) -> u8 {
        self.levels.get(at).copied().unwrap_or(POINTS)
    }

    /// The ranks after putting a point in `key` at the step numbered `at`.
    pub fn after(&self, ranks: Ranks, at: usize, key: usize) -> Ranks {
        raised(self.rules.settled(ranks, self.level(at)), key)
    }

    /// The keys open at a step.
    pub fn open(&self, ranks: Ranks, at: usize) -> Vec<usize> {
        let level = self.level(at);
        self.rules.open(self.rules.settled(ranks, level), level)
    }

    /// The keys still to be filled, by which one of them gets its last rank first. Those that never
    /// do come after, the one with the most ranks first.
    pub fn filled(&self, keys: &[usize]) -> Vec<usize> {
        let mut ranks = self.from;
        // The step each key got its last rank at.
        let mut full: BTreeMap<usize, usize> = BTreeMap::new();
        for (at, &key) in keys.iter().enumerate() {
            ranks = self.after(ranks, at, key);
            if self.rules.full(ranks, key) {
                full.entry(key).or_insert(at);
            }
        }
        let left = self
            .rules
            .ordinary()
            .filter(|&key| !self.rules.full(self.from, key));
        let mut left: Vec<usize> = left.filter(|key| keys.contains(key)).collect();
        left.sort_by_key(|&key| {
            let last = full.get(&key).copied().unwrap_or(usize::MAX);
            (last, std::cmp::Reverse(rank(&ranks, key)), key)
        });
        left
    }

    /// Every set of ranks there can be after each step; `None` where they are too many.
    pub fn states(&self) -> Option<Vec<BTreeSet<Ranks>>> {
        let mut out: Vec<BTreeSet<Ranks>> = Vec::new();
        for at in 0..self.levels.len() {
            let start = BTreeSet::from([self.from]);
            let before = out.last().unwrap_or(&start);
            let next = before.iter().flat_map(|&ranks| {
                let open = self.open(ranks, at).into_iter();
                open.map(move |key| self.after(ranks, at, key))
            });
            let next: BTreeSet<Ranks> = next.collect();
            if next.len() > MOST {
                return None;
            }
            out.push(next);
        }
        Some(out)
    }

    /// Every start and, after it, every order of the keys, with a key nobody touched yet taken
    /// either right after the start or in its turn.
    pub fn plain(&self) -> Vec<Vec<usize>> {
        let mut starts: Vec<(Vec<usize>, Ranks)> = vec![(Vec::new(), self.from)];
        let steps = self.levels.len();
        for at in 0..self.start() {
            let longer = starts.iter().flat_map(|(keys, ranks)| {
                let open = self.open(*ranks, at).into_iter();
                open.map(|key| {
                    (
                        [keys.as_slice(), &[key]].concat(),
                        self.after(*ranks, at, key),
                    )
                })
            });
            starts = longer.collect();
        }
        let mut out = BTreeSet::new();
        for (keys, ranks) in &starts {
            for turn in turns() {
                for all_first in [true, false] {
                    let (mut keys, mut ranks) = (keys.clone(), *ranks);
                    for at in keys.len()..steps {
                        let open = self.open(ranks, at);
                        let mut wanted = turn.iter().copied().filter(|key| open.contains(key));
                        let untouched = wanted
                            .clone()
                            .find(|&key| all_first && rank(&ranks, key) == 0);
                        let Some(key) = untouched.or_else(|| wanted.next()) else {
                            break;
                        };
                        ranks = self.after(ranks, at, key);
                        keys.push(key);
                    }
                    out.insert(keys);
                }
            }
        }
        out.into_iter().collect()
    }
}

/// Every order of the four keys. An ultimate that is not a key like the others is either alone or
/// not there at all, so where it stands in them changes nothing.
fn turns() -> Vec<[usize; 4]> {
    let mut out = Vec::new();
    for code in 0..256 {
        let turn = [code % 4, code / 4 % 4, code / 16 % 4, code / 64];
        if (0..4).all(|key| turn.contains(&key)) {
            out.push(turn);
        }
    }
    out
}
