//! The matches as numbers.

use std::collections::{BTreeMap, HashMap};

use gamedata::DamageType;

use super::super::damage::{only, Damage, DEALERS};
use super::played::Played;

/// Gold past which a lane is simply lost: the rest of the difference tells nothing of who met whom.
const LOST: f64 = 4000.0;

pub(super) struct Seen {
    /// The pick of each seat, by side and lane.
    pub seats: [[usize; 5]; 2],
    /// 100 when the first side won.
    pub won: f64,
    /// By lane, how much more gold the first side had at 14 minutes.
    pub gold: Option<[f64; 5]>,
    /// Patches since then.
    pub age: f64,
    /// By side, the one type of damage it has.
    pub one_type: [Option<DamageType>; 2],
    pub group: u64,
}

#[derive(Default)]
pub(super) struct Field {
    /// Every champion in every lane it was met in, by name and place in `LANES`.
    pub picks: Vec<(String, usize)>,
    pub seen: Vec<Seen>,
    /// The oldest first.
    pub patches: Vec<String>,
}

/// Groups the matches are shared out in, for whatever is told of a match from the others only.
pub(super) const GROUPS: u64 = 5;

fn numbers(patch: &str) -> Vec<u32> {
    patch.split('.').filter_map(|n| n.parse().ok()).collect()
}

fn gold([mine, theirs]: &[[[f64; 2]; 5]; 2]) -> [f64; 5] {
    std::array::from_fn(|lane| (mine[lane][0] - theirs[lane][0]).clamp(-LOST, LOST))
}

impl Field {
    pub fn new(played: &[&Played], damage: Damage) -> Field {
        let mut patches: BTreeMap<Vec<u32>, String> = BTreeMap::new();
        for one in played {
            patches.insert(numbers(&one.patch), one.patch.clone());
        }
        let place: HashMap<&str, usize> = patches
            .values()
            .enumerate()
            .map(|(at, patch)| (patch.as_str(), at))
            .collect();
        let mut picks: HashMap<(&str, usize), usize> = HashMap::new();
        let mut seat = |champion, lane| {
            let next = picks.len();
            *picks.entry((champion, lane)).or_insert(next)
        };
        let seen = played.iter().map(|one| Seen {
            seats: [0, 1].map(|side: usize| {
                std::array::from_fn(|lane| seat(one.sides[side][lane].as_str(), lane))
            }),
            won: one.wins(0),
            gold: one.at14.as_ref().map(gold),
            age: (patches.len() - 1 - place[one.patch.as_str()]) as f64,
            one_type: [0, 1]
                .map(|side: usize| only(one.sides[side].iter().take(DEALERS).map(|id| damage(id)))),
            group: one.group(GROUPS),
        });
        let seen = seen.collect();
        let mut named = vec![(String::new(), 0); picks.len()];
        for ((champion, lane), at) in picks {
            named[at] = (champion.to_string(), lane);
        }
        Field {
            picks: named,
            seen,
            patches: patches.into_values().collect(),
        }
    }

    /// What each match counts for in a table made when the patch of age `newest` was the last:
    /// half as much for every `half_life` patches it is older, and nothing if it came later.
    pub fn weights(&self, half_life: f64, newest: f64) -> Vec<f64> {
        let ages = self.seen.iter().map(|one| one.age - newest);
        ages.map(|age| {
            if age < 0.0 {
                0.0
            } else {
                0.5_f64.powf(age / half_life)
            }
        })
        .collect()
    }
}
