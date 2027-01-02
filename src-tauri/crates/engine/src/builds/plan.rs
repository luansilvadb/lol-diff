//! The whole build of a match: what is held, what is still to be bought, in order, and why.

use gamedata::{Item, LaneStart, Shares, LEAST_SHARE};

use super::choose::{best, ranked, Chosen};
use super::question::Match;
use super::reasons::reasons;
use super::scene::Scene;
use crate::live::is_finished_boots;
use crate::{Db, TextKey};

/// Finished items of a whole build, the boots apart. The bottom lane's quest gives its boots a place
/// of their own, and the support's first item never leaves the bag.
fn places(lane: Option<&str>) -> usize {
    match lane {
        Some("BOTTOM") => 6,
        Some("SUPPORT") => 4,
        _ => 5,
    }
}

/// Items worth a thought instead of one of the build.
const OTHERS: usize = 5;

/// What the game calls the Tear and all that is made of it: worth little until they have gathered
/// their mana, which takes a good part of the match.
const GATHERS: &str = "TearItems";
/// Finished items after which nobody begins one: of 11 thousand bought in patch 16.24, 2% came later.
const TOO_LATE: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub id: u32,
    pub why: Vec<TextKey>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// What the champion brings. None for one nobody has described.
    pub start: Option<LaneStart>,
    /// Finished items already held.
    pub held: Vec<u32>,
    /// Still to be bought, in order, boots included.
    pub order: Vec<Choice>,
    pub others: Vec<Choice>,
}

fn is_finished(item: &Item) -> bool {
    matches!(item.category.as_str(), "legendary" | "epic")
}

fn gathers(item: &Item) -> bool {
    item.alone.iter().any(|group| group == GATHERS)
}

/// `shares` without what would be begun too late, once this many items are finished.
fn in_time(db: &Db, game: &Match, shares: &Shares, finished: usize) -> Shares {
    let begun = game.me.items.iter().filter_map(|id| db.item(*id)).any(gathers);
    let fits = |id: u32| finished < TOO_LATE || begun || !db.item(id).is_some_and(gathers);
    shares.iter().filter(|(id, _)| fits(*id)).copied().collect()
}

pub fn plan(db: &Db, game: &Match) -> Plan {
    let lane = game.me.lane.as_deref();
    let parts: Vec<Option<f64>> = game.me.items.iter().map(|id| Some(f64::from(*id))).collect();
    let boots_held = game.me.items.iter().copied().find(|id| is_finished_boots(db, f64::from(*id)));
    let mut held: Vec<&Item> = game.me.items.iter().filter_map(|id| db.held(*id)).filter(|item| is_finished(item)).collect();
    let bag: Vec<u32> = held.iter().map(|item| item.id).chain(boots_held).collect();
    let Some(start) = db.start(&game.me.champion, lane) else { return Plan { held: bag, ..Plan::default() } };
    let begun = held.len();
    let mut order: Vec<Choice> = Vec::new();
    let told = |chosen: &Chosen| Choice { id: chosen.item.id, why: reasons(db, game, chosen) };
    while held.len() < places(lane) {
        let scene = Scene::of(db, game, held.len());
        let [first, later] = [&start.first, &start.later].map(|shares| in_time(db, game, shares, held.len()));
        let lists = if held.is_empty() { [&first, &later] } else { [&later, &first] };
        // The parts in the bag go into the next item only.
        let parts = if order.is_empty() { &parts[..] } else { &[] };
        let Some(chosen) = best(db, lists, &scene, &held, parts) else { break };
        order.push(told(&chosen));
        held.push(chosen.item);
    }
    let scene = Scene::of(db, game, begun);
    if boots_held.is_none() {
        let pair = ranked(db, &usual(&start.boots), &scene, &[], &[]).into_iter().next();
        // Boots that are not sold yet are not what to go for next.
        let after = start.boots_after.saturating_sub(begun).max(usize::from(game.boots_wait)).min(order.len());
        order.splice(after..after, pair.map(|pair| told(&pair)));
    }
    let scene = Scene::of(db, game, held.len());
    let mut others: Vec<Choice> = Vec::new();
    for list in [&start.later, &start.first] {
        for chosen in ranked(db, &usual(&in_time(db, game, list, begun)), &scene, &[], &[]) {
            let is_new = !held.iter().any(|item| item.id == chosen.item.id) && !others.iter().any(|one| one.id == chosen.item.id);
            if is_new && others.len() < OTHERS {
                others.push(told(&chosen));
            }
        }
    }
    Plan { start: Some(start.clone()), held: bag, order, others }
}

fn usual(shares: &Shares) -> Shares {
    shares.iter().filter(|(_, share)| *share >= LEAST_SHARE).copied().collect()
}
