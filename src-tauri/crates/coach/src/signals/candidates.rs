//! The items worth weighing for me: all but those whose price is mostly in stats I get nothing
//! from. Nothing is known beforehand about who uses what: a stat is tried by holding the plain
//! components that give only it, and seeing whether any fight moves.

use std::collections::BTreeMap;

use advisor::{scene_weights, Held, HeldItem, Judge, Kind, Scene, Situation};
use gamedata::gear::{GearStat, ItemSheet};

use crate::judge::MatchJudge;

/// Gold's worth of a stat it is tried with: as much as an item or two would give.
const TRIED_GOLD: f64 = 1500.0;
/// A stat giving less than this share of what the best one gives for the same gold is no use.
const NO_USE: f64 = 0.06;
/// An item is left out when this share of its price is of no use.
const WASTED: f64 = 0.45;
/// How far ahead the fights a stat is tried in are.
const AHEAD: f64 = 14.0;

/// What was left out, and what each stat gave: seconds per 1000 gold.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Cut {
    pub kept: Vec<u32>,
    pub dropped: Vec<u32>,
    pub stats: BTreeMap<GearStat, f64>,
}

/// The cheapest component that gives this stat and nothing else.
fn plain(sheets: &[ItemSheet]) -> BTreeMap<GearStat, (u32, f64, f64)> {
    let mut out: BTreeMap<GearStat, (u32, f64, f64)> = BTreeMap::new();
    for sheet in sheets.iter().filter(|s| s.pieces.is_empty() && s.price > 0) {
        let mut stats = sheet.stats.iter();
        let (Some((&stat, &amount)), None) = (stats.next(), stats.next()) else {
            continue;
        };
        let price = f64::from(sheet.price);
        let cheaper = out.get(&stat).is_none_or(|&(_, other, _)| price < other);
        if amount > 0.0 && stat != GearStat::MoveSpeed && cheaper {
            out.insert(stat, (sheet.id, price, amount));
        }
    }
    out
}

pub(crate) fn candidates(judge: &MatchJudge, now: f64, situation: &Situation) -> Cut {
    let sheets = &judge.book.items;
    let catalog = &judge.book.catalog;
    let minute = now + AHEAD;
    let weights = scene_weights(judge.me.lane, now, situation, minute);
    let value = |held: &Held| -> f64 {
        let scenes = Scene::ALL.iter();
        scenes
            .map(|&scene| weights[scene.index()] * judge.margin(held, scene, minute))
            .sum()
    };
    // Tried on top of what I usually hold by then: attack speed is nothing without damage.
    let core = judge.me.held_at(judge.book, minute);
    let base = value(&core);
    let plain = plain(sheets);
    let gains: BTreeMap<GearStat, f64> = plain
        .iter()
        .map(|(&stat, &(id, price, _))| {
            let copies = (TRIED_GOLD / price).round().max(1.0);
            let more = (0..copies as usize).map(|_| HeldItem { id, units: 0.0 });
            let held = Held::new(core.items().iter().copied().chain(more).collect());
            (stat, (value(&held) - base) / (copies * price) * 1000.0)
        })
        .collect();
    let best = gains.values().copied().fold(0.0, f64::max);
    let useless = |stat: &GearStat| gains.get(stat).is_some_and(|&gain| gain < best * NO_USE);
    let mut cut = Cut {
        stats: gains.clone(),
        ..Cut::default()
    };
    for sheet in sheets {
        let kind = catalog.get(sheet.id).map(|item| item.kind);
        if !matches!(kind, Some(Kind::Finished | Kind::Boots)) {
            continue;
        }
        let wasted: f64 = sheet
            .stats
            .iter()
            .filter(|(stat, _)| useless(stat))
            .filter_map(|(stat, amount)| plain.get(stat).map(|p| amount * p.1 / p.2))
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
    cut
}
