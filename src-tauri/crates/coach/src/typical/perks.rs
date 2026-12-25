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
}

fn loadout(build: &Build) -> Loadout {
    Loadout {
        runes: build.runes.clone(),
        shards: build.shards.clone(),
        spells: build.spells.clone(),
    }
}

/// The search of a recommendation, without the last closer look: two hundred builds weigh in it,
/// and none has to be exact.
fn page(judge: &MatchJudge, situation: &Situation, bring: &Bring) -> Option<Loadout> {
    let mut trial = Trial::new(judge, situation, Depth::FIRST.cuts, 1);
    let before = bring.before.map(loadout).filter(|b| b.runes.len() == 6);
    let found = match &before {
        Some(before) if !bring.anew => {
            let from = Found::only(before.clone());
            again(&mut trial, bring.trees, &from, &Depth::TOUCH)
        }
        _ => {
            let from = before.clone().unwrap_or_default();
            search(&mut trial, bring.trees, &from, &Depth::TABLE)
        }
    };
    let best = found.pages.into_iter().next()?.0;
    let Some(before) = before else {
        return Some(best);
    };
    let bare = Loadout {
        runes: Vec::new(),
        ..before.clone()
    };
    trial.learn(&[before.clone(), bare.clone()]);
    let value = |one: &Loadout| trial.value(one).total();
    let brings = (value(&before) - value(&bare)).max(0.0);
    let better = value(&best) - value(&before) > bring.noise * brings;
    Some(if better { best } else { before })
}

/// Only plain orders: the table is of what people usually do.
fn order(judge: &MatchJudge, situation: &Situation, bring: &Bring) -> Option<String> {
    let rules = Rules::of(judge.book.champion(&judge.me.champion)?);
    let course = Course::new(rules, [0; 4], 1);
    let found = choose(judge, &course, situation, (false, 1));
    let before = bring.before.map(|build| build.skills.as_str());
    let kept = before.and_then(|before| {
        let value = found.of(before)?;
        let brings = found.best.value - found.worst;
        (found.best.value - value <= bring.noise * brings).then(|| before.to_string())
    });
    Some(kept.unwrap_or_else(|| letters(&found.best.keys)))
}

/// Fills in what goes with the items of `build`. The judge comes back as it was, but for me.
pub(super) fn bring<'b>(
    judge: MatchJudge<'b>,
    situation: &Situation,
    bring: &Bring,
    build: &mut Build,
) -> MatchJudge<'b> {
    let me = judge
        .me
        .following(judge.book, &judge.me.player, &build.order);
    let judge = judge.with_me(me);
    if let Some(page) = page(&judge, situation, bring) {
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
    if let Some(order) = order(&judge, situation, bring) {
        build.skills = order;
    }
    judge
}
