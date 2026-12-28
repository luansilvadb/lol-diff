//! All that is told of one question asked of many matches: which item is next, or what to bring.

use std::collections::BTreeMap;

use serde::Serialize;

use super::account::{Account, Sided};
use super::compared::Compared;
use super::excess::{excesses, Excesses};
use super::kinds::Kind;
use super::loss::{loss, Loss};
use super::told::{Spot, Told};
use super::untried::{unheard, Unheard};
use crate::matches::Class;

pub(super) const LANES: [&str; 5] = ["top", "jungle", "middle", "bottom", "support"];
/// What was taken less often than this says nothing of its worth.
pub(super) const LEAST: usize = 200;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Side {
    /// Decisions looked at; those in which the engine and most people go for different things; and those
    /// among them that did as the engine says and as most people do.
    pub asked: usize,
    pub parted: usize,
    pub with_engine: usize,
    pub with_most: usize,
    pub all: Account,
    /// The matches anyone may look at, and those dealt to stay hidden.
    pub halves: [Account; 2],
    pub classes: BTreeMap<&'static str, Account>,
    pub lanes: BTreeMap<&'static str, Account>,
    pub steps: BTreeMap<usize, Account>,
    /// Without and with how common a thing is held equal.
    pub loss: [Loss; 2],
    pub excess: Excesses,
    pub untried: usize,
    pub unheard: Vec<Unheard>,
}

/// What the engine goes for and what is made, at one step of a champion in a lane.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Taught {
    pub id: u32,
    pub told: usize,
    pub made: usize,
}

/// By step, everything told or made of the places that `keep` lets through, what is told most first.
pub(super) fn taught(all: &[Told], keep: impl Fn(&Spot) -> bool) -> BTreeMap<usize, Vec<Taught>> {
    let mut found: BTreeMap<usize, BTreeMap<u32, (usize, usize)>> = BTreeMap::new();
    for one in all.iter().filter(|one| keep(&one.spot)) {
        let step = found.entry(one.spot.step).or_default();
        step.entry(one.best).or_default().0 += 1;
        step.entry(one.pick).or_default().1 += 1;
    }
    let list = |ids: BTreeMap<u32, (usize, usize)>| {
        let one = |(id, (told, made))| Taught { id, told, made };
        let mut out: Vec<Taught> = ids.into_iter().map(one).collect();
        out.sort_by_key(|one| std::cmp::Reverse((one.told, one.made)));
        out
    };
    found
        .into_iter()
        .map(|(step, ids)| (step, list(ids)))
        .collect()
}

impl Side {
    /// `kinds` tells the kinds of effect of what is taken. All but `excess.wins` is of those the
    /// engine was asked about, which `sided` is of too.
    pub fn new(compared: Compared, sided: &Sided, kinds: impl Fn(u32) -> Vec<Kind>) -> Side {
        let all = compared.asked;
        let half = |hidden: bool| Sided::new(all, |one| one.hidden == hidden).account(|_| true);
        let count = |with: bool| all.iter().filter(|one| one.sided() == Some(with)).count();
        let steps: std::collections::BTreeSet<usize> =
            all.iter().map(|one| one.spot.step).collect();
        let whole = [false, true].map(|common| loss(all, common, |_| true));
        // What a second left behind loses, a second gained wins.
        let rate = (-whole[0].second.mean).max(0.0);
        let class = |class: Class| (class.name(), sided.account(|spot| spot.class == class));
        let lane = |(at, &name)| (name, sided.account(|spot| spot.lane == at));
        Side {
            asked: all.len(),
            parted: all.iter().filter(|one| one.best != one.usual).count(),
            with_engine: count(true),
            with_most: count(false),
            all: sided.account(|_| true),
            halves: [half(false), half(true)],
            classes: Class::ALL.into_iter().map(class).collect(),
            lanes: LANES.iter().enumerate().map(lane).collect(),
            steps: steps
                .into_iter()
                .map(|step| (step, sided.account(|spot| spot.step == step)))
                .collect(),
            excess: excesses(compared, rate, LEAST, kinds),
            loss: whole,
            untried: all
                .iter()
                .filter(|one| one.times < super::made::UNTRIED)
                .count(),
            unheard: unheard(all),
        }
    }
}
