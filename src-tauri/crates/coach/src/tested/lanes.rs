//! By champion and lane, which is how everything is counted: a lane goes by its own matches where
//! there are enough of them, and all the lanes of a champion together are always told.

use std::collections::BTreeMap;

use super::table::{Enough, ALL};

/// By champion id, then by lane as `gamedata::ROLES` names it, or `ALL`.
pub type ByLane<T> = BTreeMap<String, BTreeMap<String, T>>;

/// How to read one count: the matches in it, and how to add another one to it.
pub(super) type Sums<Of> = (fn(&Of) -> u32, fn(&mut Of, &Of));

/// What `tried` makes of each count, all of them under `champion|LANE`.
pub(super) fn by_lane<Of: Default, T>(
    counted: &BTreeMap<String, Of>,
    (matches, add): Sums<Of>,
    tried: impl Fn(&Of, &Enough) -> T,
) -> ByLane<T> {
    let enough = Enough::default();
    let mut out = ByLane::new();
    let mut whole: BTreeMap<&str, Of> = BTreeMap::new();
    for (key, of) in counted {
        let Some((champion, lane)) = key.split_once('|') else {
            continue;
        };
        add(whole.entry(champion).or_default(), of);
        if matches(of) >= enough.lane {
            let lanes = out.entry(champion.to_string()).or_default();
            lanes.insert(lane.to_string(), tried(of, &enough));
        }
    }
    for (champion, of) in &whole {
        let lanes = out.entry(champion.to_string()).or_default();
        lanes.insert(ALL.to_string(), tried(of, &enough));
    }
    out
}
