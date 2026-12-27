//! Where an ability point may go, by how many ranks the game says each key has. The exceptions
//! come out of those figures alone: whoever starts with the ultimate has one rank more of it,
//! whoever has basic abilities enough for every point pays nothing for it, and an ultimate with as
//! many ranks as the rest is a key like any other.

use gamedata::Champion;

/// Ranks of Q, W, E and R.
pub(crate) type Ranks = [u8; 4];

pub(crate) const KEYS: [char; 4] = ['Q', 'W', 'E', 'R'];
/// The place of the ultimate, and how many basic abilities come before it.
pub(super) const R: usize = 3;

/// The ranks of a key; one there is not has none.
pub(super) fn rank(ranks: &Ranks, key: usize) -> u8 {
    ranks.get(key).copied().unwrap_or(0)
}

/// `ranks` with one more of `key`.
pub(super) fn raised(mut ranks: Ranks, key: usize) -> Ranks {
    if let Some(rank) = ranks.get_mut(key) {
        *rank = rank.saturating_add(1);
    }
    ranks
}

/// One a level. The levels past the last, which only a quest gives, bring none.
pub(crate) const POINTS: u8 = 18;
/// Levels at which an ultimate gains a rank.
const ULTIMATE: [u8; 3] = [6, 11, 16];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ultimate {
    /// Takes a point at each of its levels, on top of the ranks there from the start.
    Paid {
        given: u8,
    },
    /// Gains its ranks by itself, or has a single one from the start.
    Free {
        given: u8,
    },
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rules {
    most: Ranks,
    ultimate: Ultimate,
}

/// Ranks an ultimate has gained by this level.
fn gained(level: u8) -> u8 {
    ULTIMATE.iter().filter(|&&at| at <= level).count() as u8
}

impl Rules {
    pub fn of(champion: &Champion) -> Rules {
        let most = KEYS.map(|key| {
            let mut spells = champion.spells.iter();
            let spell = spells.find(|spell| spell.key.starts_with(key));
            spell.map_or(0, |spell| spell.maxrank.min(u32::from(POINTS)) as u8)
        });
        let basic: u8 = most[..R].iter().sum();
        let usual = ULTIMATE.len() as u8;
        let given = match most[R] {
            1 => 1,
            most => most.saturating_sub(usual),
        };
        let ultimate = if most[R] > usual + 1 {
            Ultimate::Key
        } else if basic >= POINTS {
            Ultimate::Free { given }
        } else {
            Ultimate::Paid { given }
        };
        Rules { most, ultimate }
    }

    /// `ranks` with what comes by itself at `level`, and nothing the game would not let through.
    pub fn settled(&self, ranks: Ranks, level: u8) -> Ranks {
        let mut out: Ranks =
            std::array::from_fn(|key| rank(&ranks, key).min(rank(&self.most, key)));
        out[R] = match self.ultimate {
            Ultimate::Paid { given } => out[R].max(given),
            Ultimate::Free { given } => (given + gained(level)).min(self.most[R]),
            Ultimate::Key => out[R],
        };
        out
    }

    /// Points these ranks took.
    pub fn spent(&self, ranks: Ranks) -> u8 {
        let basic: u8 = ranks[..R].iter().sum();
        basic
            + match self.ultimate {
                Ultimate::Paid { given } => ranks[R].saturating_sub(given),
                Ultimate::Free { .. } => 0,
                Ultimate::Key => ranks[R],
            }
    }

    /// The keys whose ranks are a matter of choice, and not of the level alone.
    pub fn ordinary(&self) -> std::ops::Range<usize> {
        match self.ultimate {
            Ultimate::Key => 0..R + 1,
            _ => 0..R,
        }
    }

    pub fn full(&self, ranks: Ranks, key: usize) -> bool {
        rank(&ranks, key) >= rank(&self.most, key)
    }

    /// The keys a point may go to at `level`. An ultimate that is due goes before any other: it is
    /// alone in the list.
    pub fn open(&self, ranks: Ranks, level: u8) -> Vec<usize> {
        if let Ultimate::Paid { given } = self.ultimate {
            if ranks[R] < (given + gained(level)).min(self.most[R]) {
                return vec![R];
            }
        }
        let keys = self.ordinary();
        // A key never has more ranks than half of the levels, rounded up.
        keys.filter(|&key| !self.full(ranks, key) && 2 * rank(&ranks, key) < level)
            .collect()
    }

    /// The ranks someone who goes by `order` from `seen` on has at `level`. Nobody has to have gone
    /// by it so far: each point goes to the first key the order is ahead in.
    pub fn follow(&self, seen: Ranks, order: &str, level: u8) -> Ranks {
        let level = level.min(POINTS);
        let mut ranks = self.settled(seen, level);
        for _ in self.spent(ranks)..level {
            let Some(key) = self.next(ranks, order, self.spent(ranks) + 1) else {
                break;
            };
            ranks = raised(ranks, key);
        }
        ranks
    }

    /// Where `order` puts a point at `level`.
    fn next(&self, ranks: Ranks, order: &str, level: u8) -> Option<usize> {
        let open = self.open(ranks, level);
        let mut due = self.settled([0; 4], 1);
        let mut keys = order.chars().filter_map(place);
        let ahead = keys.find(|&key| {
            due = raised(due, key);
            rank(&due, key) > rank(&ranks, key) && open.contains(&key)
        });
        ahead.or_else(|| open.first().copied())
    }
}

/// The key a letter stands for.
pub(crate) fn place(letter: char) -> Option<usize> {
    KEYS.iter().position(|&key| key == letter)
}
