//! How much gold a player has made, read from whatever is known of them.

use advisor::economy::income::gold_at;
use advisor::{visit_gap, Catalog, Kind, Lane};

/// Gold gone in potions and wards, as a share of what the inventory is worth.
const USED_UP: f64 = 0.04;
/// Everyone starts with this.
const STARTING_GOLD: f64 = 500.0;
/// What a kill and an assist bring, bounties and shared gold averaged out.
const KILL_GOLD: f64 = 300.0;
const ASSIST_GOLD: f64 = 120.0;
/// Takedowns a minute of an average player, already inside the average gold.
const USUAL_KILLS: f64 = 0.17;
const USUAL_ASSISTS: f64 = 0.25;

/// Gold an inventory took. What another item turned into cost what that one did.
pub(crate) fn spent(catalog: &Catalog, ids: impl Iterator<Item = u32>) -> f64 {
    ids.filter(|&id| catalog.get(id).is_some_and(|i| i.kind != Kind::Extra))
        .map(|id| catalog.price(id))
        .sum()
}

/// Gold a player carries around on average: half of what comes in between two trips to base.
fn in_pocket(lane: Lane, minute: f64) -> f64 {
    let gap = visit_gap(minute);
    (gold_at(lane, minute) - gold_at(lane, minute - gap)) / 2.0
}

/// The best guess, from the surest source to the vaguest: the gold itself, the inventory, the
/// score, the average of the lane.
pub(crate) fn earned(
    lane: Lane,
    minute: f64,
    gold: Option<f64>,
    inventory: Option<f64>,
    score: Option<[u32; 3]>,
) -> f64 {
    let sane = |gold: &f64| gold.is_finite() && *gold >= 0.0;
    let usual = gold_at(lane, minute);
    if let Some(gold) = gold.filter(sane) {
        return gold.max(inventory.unwrap_or(0.0));
    }
    if let Some(spent) = inventory {
        return (spent * (1.0 + USED_UP) + in_pocket(lane, minute)).max(STARTING_GOLD);
    }
    let Some([kills, _, assists]) = score else {
        return usual;
    };
    let more = KILL_GOLD * (f64::from(kills) - USUAL_KILLS * minute)
        + ASSIST_GOLD * (f64::from(assists) - USUAL_ASSISTS * minute);
    // A bad score still leaves the gold that comes by itself.
    (usual + more).max(usual * 0.6)
}
