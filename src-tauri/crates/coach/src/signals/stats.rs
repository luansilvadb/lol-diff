//! What gold put in each stat gives me. Nothing is known beforehand about who uses what: a stat
//! is tried by holding the plain components that give only it, and seeing whether any fight moves.

use std::collections::BTreeMap;

use advisor::{paired, Held, HeldItem, Scene};
use gamedata::gear::{GearStat, ItemSheet};

use crate::judge::MatchJudge;

/// Gold's worth of a stat it is tried with: as much as an item or two would give.
const TRIED_GOLD: f64 = 1500.0;

/// A component that gives one stat and nothing else.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plain {
    pub id: u32,
    pub price: f64,
    pub amount: f64,
}

/// The cheapest one for each stat that has any. Speed is most of all for walking between fights,
/// which none of them can tell.
pub(crate) fn plain(sheets: &[ItemSheet]) -> BTreeMap<GearStat, Plain> {
    let mut out: BTreeMap<GearStat, Plain> = BTreeMap::new();
    for sheet in sheets.iter().filter(|s| s.pieces.is_empty() && s.price > 0) {
        let mut stats = sheet.stats.iter();
        let (Some((&stat, &amount)), None) = (stats.next(), stats.next()) else {
            continue;
        };
        let price = f64::from(sheet.price);
        let cheaper = out.get(&stat).is_none_or(|other| price < other.price);
        if amount > 0.0 && stat != GearStat::MoveSpeed && cheaper {
            let id = sheet.id;
            out.insert(stat, Plain { id, price, amount });
        }
    }
    out
}

/// Seconds that 1000 gold of each stat gives in a fight of each scene at `minute`, on top of what
/// I usually hold by then: attack speed is nothing without damage. Scenes that never come up,
/// by `weights`, are not fought.
pub(crate) fn stats(
    judge: &MatchJudge,
    weights: [f64; 3],
    minute: f64,
) -> BTreeMap<GearStat, [f64; 3]> {
    let margins = |held: &Held| {
        Scene::ALL.map(|scene| match *scene.of(&weights) > 0.0 {
            true => advisor::Judge::margin(judge, held, scene, minute),
            false => 0.0,
        })
    };
    let core = judge.me.held_at(judge.book, minute);
    let base = margins(&core);
    let gain = |(stat, plain): (GearStat, Plain)| {
        let copies = (TRIED_GOLD / plain.price).round().max(1.0);
        let more = HeldItem {
            id: plain.id,
            units: 0.0,
        };
        let more = std::iter::repeat_n(more, copies as usize);
        let held = Held::new(core.items().iter().copied().chain(more).collect());
        let with = margins(&held);
        let thousands = copies * plain.price / 1000.0;
        let gains = paired(with, base, |with, without| (with - without) / thousands);
        (stat, gains)
    };
    plain(&judge.book.items).into_iter().map(gain).collect()
}

/// What a scene-by-scene gain comes to in a minute.
pub(crate) fn total(gains: &[f64; 3], weights: [f64; 3]) -> f64 {
    gains
        .iter()
        .zip(weights)
        .map(|(gain, often)| gain * often)
        .sum()
}
