//! The items worth weighing for me: all but those whose price is mostly in stats I get nothing
//! from (`stats`).

use std::collections::BTreeMap;

use advisor::{scene_weights, Kind, Situation};
use gamedata::gear::GearStat;

use super::stats::{plain, stats, total};
use crate::judge::MatchJudge;

/// A stat giving less than this share of what the best one gives for the same gold is no use.
const NO_USE: f64 = 0.06;
/// An item is left out when this share of its price is of no use.
const WASTED: f64 = 0.45;
/// How far ahead the fights a stat is tried in are.
const AHEAD: f64 = 14.0;

/// What was left out, and what each stat gave: seconds a minute for each 1000 gold.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Cut {
    pub kept: Vec<u32>,
    pub dropped: Vec<u32>,
    pub stats: BTreeMap<GearStat, f64>,
}

pub(crate) fn candidates(judge: &MatchJudge, now: f64, situation: &Situation) -> Cut {
    let (sheets, catalog) = (&judge.book.items, &judge.book.catalog);
    let minute = now + AHEAD;
    let weights = scene_weights(judge.me.lane, now, situation, minute);
    let gains = stats(judge, weights, minute);
    let gains: BTreeMap<GearStat, f64> = gains
        .iter()
        .map(|(&stat, gain)| (stat, total(gain, weights)))
        .collect();
    let plain = plain(sheets);
    let best = gains.values().copied().fold(0.0, f64::max);
    let useless = |stat: &GearStat| gains.get(stat).is_some_and(|&gain| gain < best * NO_USE);
    let mut cut = Cut::default();
    for sheet in sheets {
        let kind = catalog.get(sheet.id).map(|item| item.kind);
        if !matches!(kind, Some(Kind::Finished | Kind::Boots)) {
            continue;
        }
        let wasted: f64 = sheet
            .stats
            .iter()
            .filter(|(stat, _)| useless(stat))
            .filter_map(|(stat, amount)| plain.get(stat).map(|p| amount * p.price / p.amount))
            .sum();
        // Boots are few and are bought for their speed: all of them stay.
        let keep = kind == Some(Kind::Boots) || wasted < WASTED * f64::from(sheet.price);
        let list = if keep {
            &mut cut.kept
        } else {
            &mut cut.dropped
        };
        list.push(sheet.id);
    }
    cut.stats = gains;
    cut
}
