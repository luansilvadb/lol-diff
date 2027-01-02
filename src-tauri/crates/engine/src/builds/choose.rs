//! One item for one place of a build: how many people start from it, on a scale where twice as many
//! is always the same step, and what the rules find it worth in this match.

use gamedata::{Item, Shares, LEAST_SHARE};

use super::rules::RULES;
use super::scene::Scene;
use crate::attributes::ItemNumbers;
use crate::{plan_item, Db};

/// What a finished item would be worth for being all but finished: whoever holds most of the parts
/// of one goes on with it, unless the match asks loudly for another.
const BEGUN: f64 = 2.0;

pub(super) struct Chosen<'a> {
    pub item: &'a Item,
    pub score: f64,
    /// What each rule gave it, in their order.
    pub rules: [f64; RULES.len()],
}

/// Whether both can be held: of some kinds of item the game allows only one.
fn goes_with(one: &Item, other: &Item) -> bool {
    one.id != other.id && !one.alone.iter().any(|group| other.alone.contains(group))
}

/// The share of its price already paid in parts.
fn begun(db: &Db, item: &Item, parts: &[Option<f64>]) -> f64 {
    let left = plan_item(db, item.id, parts).map_or(f64::NAN, |tree| tree.cost) / item.gold("total");
    if left.is_finite() { (1.0 - left).clamp(0.0, 1.0) } else { 0.0 }
}

/// The items of `shares` that can still be bought beside `held`, the best first. `parts`: what is
/// held that may go into one.
pub(super) fn ranked<'a>(
    db: &'a Db, shares: &Shares, scene: &Scene, held: &[&Item], parts: &[Option<f64>],
) -> Vec<Chosen<'a>> {
    let known = shares.iter().filter_map(|(id, share)| Some((db.item(*id)?, *share)));
    let fitting = known.filter(|(item, share)| *share > 0.0 && held.iter().all(|other| goes_with(item, other)));
    let mut all: Vec<Chosen> = fitting
        .map(|(item, share)| {
            let rules = RULES.each_ref().map(|rule| (rule.worth)(item, scene));
            let score = share.ln() + rules.iter().sum::<f64>() + BEGUN * begun(db, item, parts);
            Chosen { item, score, rules }
        })
        .collect();
    // Of equals the more usual one, which comes first in the list.
    all.sort_by(|a, b| b.score.total_cmp(&a.score));
    all
}

/// The best of the first list that has anything to offer: what the champion goes for there, then
/// what few people buy there, then what it goes for in another place of the build.
pub(super) fn best<'a>(
    db: &'a Db, lists: [&Shares; 2], scene: &Scene, held: &[&Item], parts: &[Option<f64>],
) -> Option<Chosen<'a>> {
    let usual = |shares: &Shares, usual: bool| -> Shares {
        shares.iter().filter(|(_, share)| (*share >= LEAST_SHARE) == usual).copied().collect()
    };
    let [here, elsewhere] = lists;
    let lists = [usual(here, true), usual(here, false), usual(elsewhere, true)];
    lists.iter().find_map(|shares| ranked(db, shares, scene, held, parts).into_iter().next())
}
