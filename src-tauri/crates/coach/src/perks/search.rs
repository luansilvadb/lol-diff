//! Finds the best page and spells. What each rune brings alone says which pages are worth a look;
//! from there on pages are only judged whole, because runes make each other stronger or useless.

use super::depth::Depth;
use super::improve::{by_keystone, improve, sorted};
use super::page::{Loadout, Solo, Trees};
use super::trial::{Known, Trial};
use super::{pairs, shards};
use crate::tested::Allowed;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Found {
    /// The best page of each keystone looked at closely, best first.
    pub pages: Vec<(Loadout, f64)>,
    solo: Solo,
    /// What was learned on the way, when there is to be a second look.
    pub known: Known,
}

impl Found {
    /// The same, to go on with these pages alone.
    pub fn of(&self, pages: &[Loadout]) -> Found {
        Found {
            pages: pages.iter().map(|page| (page.clone(), 0.0)).collect(),
            solo: self.solo.clone(),
            known: self.known.clone(),
        }
    }

    /// A page to start again from.
    pub fn only(page: Loadout) -> Found {
        Found {
            pages: vec![(page, 0.0)],
            solo: Solo::new(),
            known: Known::new(),
        }
    }
}

/// What each rune and each second spell brings, on top of the shards and spells of `from`.
fn alone(trial: &mut Trial, trees: &Trees, from: &Loadout, glance: bool) -> Solo {
    let bare = Loadout {
        runes: Vec::new(),
        ..from.clone()
    };
    let with = |id: u32| Loadout {
        runes: vec![id],
        ..bare.clone()
    };
    let ids = trees.all();
    let mut wanted: Vec<Loadout> = ids.iter().map(|&id| with(id)).collect();
    wanted.push(bare.clone());
    if glance {
        let values = trial.glance(&wanted);
        let base = values.last().copied().unwrap_or(0.0);
        let gains = values.into_iter().map(|value| value - base);
        return ids.into_iter().zip(gains).collect();
    }
    trial.learn(&wanted);
    let base = trial.value(&bare).total();
    let gains = ids
        .iter()
        .map(|&id| (id, trial.value(&with(id)).total() - base));
    gains.collect()
}

fn found(trial: &Trial, pages: Vec<Loadout>, solo: Solo) -> Found {
    let valued = sorted(trial, pages).into_iter();
    Found {
        pages: valued
            .map(|page| {
                let value = trial.value(&page).total();
                (page, value)
            })
            .collect(),
        solo,
        known: Known::new(),
    }
}

/// Leaves the `count` best pages, each of another keystone. Where nobody who brings any of those
/// builds what they were weighed with, the last of them gives way to the best page of somebody who
/// does.
fn leading(all: &mut Vec<Loadout>, count: usize, suits: impl Fn(&Loadout) -> bool) {
    let rest = all.split_off(count.min(all.len()));
    if !all.iter().any(&suits) {
        if let Some(other) = rest.into_iter().find(suits) {
            all.truncate(count.saturating_sub(1));
            all.push(other);
        }
    }
}

/// From nothing but the spells and shards that are usual, or any. `order` is what I am held to buy.
pub(crate) fn search(
    trial: &mut Trial,
    trees: &Trees,
    usual: &Loadout,
    order: &[u32],
    depth: &Depth,
) -> Found {
    let allowed = Allowed::to_me(trial.judge);
    let pairs = pairs(trial.judge.me.lane, &allowed);
    let shards = shards(&allowed);
    let from = Loadout {
        runes: Vec::new(),
        shards: match shards.contains(&usual.shards) {
            true => usual.shards.clone(),
            false => shards.into_iter().next().unwrap_or_default(),
        },
        spells: match usual.spells.len() {
            2 if usual.spells.iter().all(|&id| allowed.spell(id)) => usual.spells.clone(),
            _ => pairs.into_iter().next().unwrap_or_default(),
        },
    };
    let solo = alone(trial, trees, &from, depth.glance);
    let pages = trees.promising(&solo, depth.pairs).into_iter();
    let mut pages: Vec<Loadout> = pages
        .take(depth.pages)
        .map(|runes| Loadout {
            runes,
            ..from.clone()
        })
        .collect();
    // The usual page is as good a place to begin as any.
    if usual.runes.len() == 6 && usual.runes.iter().all(|&id| allowed.rune(id)) {
        pages.push(Loadout {
            runes: usual.runes.clone(),
            ..from
        });
    }
    trial.learn(&pages);
    let mut first = by_keystone(trial, pages);
    let me = &trial.judge.me;
    let to = Allowed::to(trial.judge.book, &me.champion, me.lane);
    leading(&mut first, depth.keystones, |page| {
        let to = to.clone().choosing(page.keystone(), None);
        to.suits(order)
    });
    let none = Known::new();
    let improved: Vec<Loadout> = first
        .into_iter()
        .map(|page| improve(trial, (trees, &solo, &none), page, 1, false))
        .collect();
    let mut pages = sorted(trial, improved);
    // Only those that will be told have to be right to the last piece.
    for page in pages.iter_mut().take(depth.told) {
        *page = improve(
            trial,
            (trees, &solo, &none),
            page.clone(),
            depth.rounds,
            true,
        );
    }
    found(trial, pages, solo)
}

/// From pages already chosen for a slightly different match.
pub(crate) fn again(trial: &mut Trial, trees: &Trees, before: &Found, depth: &Depth) -> Found {
    let pages = before.pages.iter();
    let improved: Vec<Loadout> = pages
        .map(|(page, _)| {
            improve(
                trial,
                (trees, &before.solo, &before.known),
                page.clone(),
                depth.rounds,
                true,
            )
        })
        .collect();
    found(trial, improved, before.solo.clone())
}
