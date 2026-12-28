//! What to walk out of base with at the very start: starting items lead to nothing, so the
//! planner never weighs them, and they are chosen here by the fights of the first minutes.

use advisor::{scene_weights, Held, HeldItem, Kind, Lane};

use gamedata::gear::ItemSheet;

use crate::judge::MatchJudge;
use crate::tested::Allowed;

/// Minutes at which the first item has to be of use.
const EARLY: [f64; 2] = [2.0, 5.0];
/// Past this minute the match has started.
const STARTED: f64 = 1.5;

/// The starting items a lane may have, of those tried there: jungle and support begin with the item
/// of their quest.
fn starters(judge: &MatchJudge, gold: f64) -> Vec<u32> {
    let kind = match judge.me.lane {
        Lane::Jungle => Kind::Jungle,
        Lane::Support => Kind::Support,
        _ => Kind::Starter,
    };
    // The later forms of a support's item cost the same but only come with time: the one sold is
    // the one that still turns into something.
    let sold = |sheet: &ItemSheet| {
        kind != Kind::Support || sheet.growth.iter().any(|growth| growth.becomes.is_some())
    };
    let book = judge.book;
    let sheets = book.items.iter().filter(|sheet| sold(sheet));
    let items = sheets.filter_map(|sheet| book.catalog.get(sheet.id));
    let affordable = items.filter(|item| item.kind == kind && item.price <= gold);
    let allowed = Allowed::to_me(judge);
    let ids = affordable.map(|item| item.id);
    ids.filter(|&id| allowed.item(id)).collect()
}

/// The best start, when there is still one to choose.
pub(crate) fn starter(judge: &MatchJudge, minute: f64, gold: f64) -> Option<u32> {
    let owned = &judge.me.player.owned;
    if minute > STARTED || !owned.is_empty() {
        return None;
    }
    let allowed = Allowed::to_me(judge);
    let worth = |id: u32| -> f64 {
        let held = Held::new(vec![HeldItem { id, units: 0.0 }]);
        let at = |minute| {
            let weights = scene_weights(judge.me.lane, minute, &judge.book.usual(), minute);
            judge.worth(&held, weights, minute)
        };
        let fought: f64 = EARLY.iter().map(|&minute| at(minute)).sum();
        // A sum of two moments: the handicap is in the measure of one.
        fought - EARLY.len() as f64 * allowed.start_cost(id)
    };
    let all = starters(judge, gold).into_iter().map(|id| (worth(id), id));
    all.max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
        .map(|(_, id)| id)
}
