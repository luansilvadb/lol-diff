//! Finds the best page and spells. What each rune brings alone says which pages are worth a look;
//! from there on pages are only judged whole, because runes make each other stronger or useless.

use super::depth::Depth;
use super::improve::{by_keystone, improve, sorted};
use super::page::{any_shards, Loadout, Solo, Trees};
use super::trial::{Known, Trial};
use super::{others, FLASH};

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Found {
    /// The best page of each keystone looked at closely, best first.
    pub pages: Vec<(Loadout, f64)>,
    solo: Solo,
    /// What was learned on the way, when there is to be a second look.
    pub known: Known,
}

impl Found {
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

/// From nothing but the spells and shards that are usual, or any.
pub(crate) fn search(trial: &mut Trial, trees: &Trees, usual: &Loadout, depth: &Depth) -> Found {
    let second = others(trial.judge.me.lane).first().copied();
    let from = Loadout {
        runes: Vec::new(),
        shards: match usual.shards.len() {
            3 => usual.shards.clone(),
            _ => any_shards(),
        },
        spells: match usual.spells.len() {
            2 => usual.spells.clone(),
            _ => [FLASH].into_iter().chain(second).collect(),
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
    if usual.runes.len() == 6 {
        pages.push(Loadout {
            runes: usual.runes.clone(),
            ..from
        });
    }
    trial.learn(&pages);
    let mut first = by_keystone(trial, pages);
    first.truncate(depth.keystones);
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
    let pages = before.pages.iter().take(depth.told);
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
