//! What a champion usually brings to its build: runes, shards and spells by the search a
//! recommendation makes (`perks`), and the order of its abilities (`skills`).

use advisor::Situation;

use super::Build;
use crate::future::{Perks, Skills};
use crate::judge::MatchJudge;
use crate::perks::{again, search, Depth, Found, Loadout, Trees, Trial};
use crate::skills::{choose, letters, Course, Rules};

/// What to look for, and against what.
pub(super) struct Bring<'a> {
    pub trees: &'a Trees,
    /// What was usual in the round before, once there is something.
    pub before: Option<&'a Build>,
    /// Whether every page is looked at again, and not only those next to the one there was.
    pub anew: bool,
    /// Part of what it brings by which another choice has to be better to take its place.
    pub noise: f64,
    /// Whether whoever brings this keystone buys all of an order.
    pub suits: &'a dyn Fn(Option<u32>, &[u32]) -> bool,
    /// What whoever brings a page buys.
    pub buys: &'a dyn Fn(&Loadout) -> Vec<u32>,
}

pub(super) fn loadout(build: &Build) -> Loadout {
    Loadout {
        runes: build.runes.clone(),
        shards: build.shards.clone(),
        spells: build.spells.clone(),
    }
}

/// The pages found for `judge`, who buys `order`, best first: those of a few keystones, each with
/// what it is worth. The search of a recommendation, without the last closer look: two hundred
/// builds weigh in it, and none has to be exact.
fn pages(
    judge: &MatchJudge,
    situation: &Situation,
    bring: &Bring,
    order: &[u32],
) -> Vec<(Loadout, f64)> {
    let mut trial = Trial::new(judge, situation, Depth::FIRST.cuts, 1);
    let before = bring.before.map(loadout).filter(|b| b.runes.len() == 6);
    let found = match &before {
        Some(before) if !bring.anew => {
            let from = Found::only(before.clone());
            again(&mut trial, bring.trees, &from, &Depth::TOUCH)
        }
        _ => {
            let from = before.clone().unwrap_or_default();
            search(&mut trial, bring.trees, &from, order, &Depth::TABLE)
        }
    };
    let mut pages = found.pages;
    let Some((best, before)) = pages.first().map(|(best, _)| best.clone()).zip(before) else {
        return pages;
    };
    let bare = Loadout {
        runes: Vec::new(),
        ..before.clone()
    };
    trial.learn(&[before.clone(), bare.clone()]);
    let value = |one: &Loadout| trial.value(one).total();
    let proven = |one: &Loadout| trial.value(one).proven();
    let brings = (proven(&before) - proven(&bare)).max(0.0);
    if value(&best) - value(&before) <= bring.noise * brings {
        let kept = value(&before);
        pages.retain(|(page, _)| page.keystone() != before.keystone());
        pages.insert(0, (before, kept));
    }
    pages
}

/// The best page of all, each weighed with what whoever brings it buys: `order` where that goes with
/// it, or an order of its own that `buys` tells.
fn page<'b>(
    mut judge: MatchJudge<'b>,
    situation: &Situation,
    bring: &Bring,
    build: &mut Build,
) -> (MatchJudge<'b>, Option<Loadout>) {
    let found = pages(&judge, situation, bring, &build.order);
    let suits = |page: &Loadout| (bring.suits)(page.keystone(), &build.order);
    let Some((best, _)) = found.first() else {
        return (judge, None);
    };
    if suits(best) {
        let best = best.clone();
        return (judge, Some(best));
    }
    let mut ways: Vec<(f64, Loadout, Vec<u32>)> = Vec::new();
    for (page, value) in &found {
        if suits(page) {
            ways.push((*value, page.clone(), build.order.clone()));
            continue;
        }
        let order = (bring.buys)(page);
        judge = buying(judge, &order);
        let mut trial = Trial::new(&judge, situation, Depth::FIRST.cuts, 1);
        trial.learn(std::slice::from_ref(page));
        ways.push((trial.value(page).total(), page.clone(), order));
    }
    // The first of equals, which the search liked better.
    let best = ways
        .into_iter()
        .reduce(|a, b| if b.0 > a.0 { b } else { a });
    let Some((_, page, order)) = best else {
        return (judge, None);
    };
    build.order = order;
    (buying(judge, &build.order), Some(page))
}

fn buying<'b>(judge: MatchJudge<'b>, order: &[u32]) -> MatchJudge<'b> {
    let me = judge.me.following(judge.book, &judge.me.player, order);
    judge.with_me(me)
}

/// Only plain orders: the table is of what people usually do.
fn order(
    judge: &MatchJudge,
    situation: &Situation,
    bring: &Bring,
    items: &[u32],
) -> Option<String> {
    let rules = Rules::of(judge.book.champion(&judge.me.champion)?);
    let course = Course::new(rules, [0; 4], 1);
    let found = choose(judge, &course, situation, items, (false, 1));
    let before = bring.before.map(|build| build.skills.as_str());
    let kept = before.and_then(|before| {
        let value = found.of(before)?;
        let brings = found.best.value - found.worst;
        (found.best.score() - value <= bring.noise * brings).then(|| before.to_string())
    });
    Some(kept.unwrap_or_else(|| letters(&found.best.keys)))
}

/// Fills in what goes with the items of `build`, and other items where the best page asks for them.
/// The judge comes back as it was, but for me.
pub(super) fn bring<'b>(
    judge: MatchJudge<'b>,
    situation: &Situation,
    bring: &Bring,
    build: &mut Build,
) -> MatchJudge<'b> {
    let judge = buying(judge, &build.order);
    let (judge, page) = page(judge, situation, bring, build);
    if let Some(page) = page {
        build.runes = page.runes;
        build.shards = page.shards;
        build.spells = page.spells;
    }
    let me = judge.me.with_perks(Perks {
        runes: build.runes.clone(),
        shards: build.shards.clone(),
        spells: build.spells.clone(),
        skills: Skills::usual(bring.before),
        ..judge.me.perks.clone()
    });
    let judge = judge.with_me(me);
    if let Some(order) = order(&judge, situation, bring, &build.order) {
        build.skills = order;
    }
    judge
}
