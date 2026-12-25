//! What each way of having spent the points is worth in the time spent at each level.

use std::collections::{BTreeMap, BTreeSet};

use advisor::{outlook, Held, Situation, Span};

use super::orders::Course;
use super::rules::Ranks;
use crate::future::{Perks, Skills};
use crate::judge::MatchJudge;
use crate::parallel;

/// How finely the minutes are cut to see each level go by.
const STEP: f64 = 0.25;
/// Past this many minutes from now nothing is weighed.
const AHEAD: f64 = 30.0;

/// The stretch of the match spent at each level, from now on.
pub(super) fn levels(judge: &MatchJudge, situation: &Situation) -> Vec<(u8, Span)> {
    let me = &judge.me;
    let now = me.player.minute;
    let mut cuts = vec![now];
    let steps = (AHEAD / STEP) as usize;
    let minutes = (0..steps).map(|step| now + step as f64 * STEP);
    for (before, after) in minutes.clone().zip(minutes.skip(1)) {
        if me.level_at(before) != me.level_at(after) {
            cuts.push(after);
        }
    }
    cuts.push(now + AHEAD);
    let spans = outlook(me.lane, now, situation, &cuts);
    spans
        .into_iter()
        .map(|span| (me.level_at(span.minute), span))
        .collect()
}

/// The ranks each level is spent with when `keys` are followed.
pub(super) fn walk(course: &Course, keys: &[usize]) -> Vec<(u8, Ranks)> {
    let mut ranks = course.from;
    let mut out: Vec<(u8, Ranks)> = Vec::new();
    for (at, &key) in keys.iter().enumerate() {
        ranks = course.after(ranks, at, key);
        let level = course.levels[at];
        match out.last_mut().filter(|(last, _)| *last == level) {
            Some(last) => last.1 = ranks,
            None => out.push((level, ranks)),
        }
    }
    out
}

pub(super) struct Answers {
    worth: BTreeMap<(u8, Ranks), f64>,
    /// Questions asked.
    pub calls: usize,
}

impl Answers {
    /// What `wanted` bring in the time spent at their level.
    pub fn ask(
        judge: &MatchJudge,
        spans: &[(u8, Span)],
        wanted: BTreeSet<(u8, Ranks)>,
        threads: usize,
    ) -> Answers {
        let of = |level: u8| spans.iter().filter(move |(at, _)| *at == level);
        let wanted: Vec<(u8, Ranks)> = wanted.into_iter().collect();
        let held: BTreeMap<u8, Vec<Held>> = spans
            .iter()
            .map(|&(level, _)| {
                let held = of(level).map(|(_, span)| judge.me.held_at(judge.book, span.minute));
                (level, held.collect())
            })
            .collect();
        let asked = |&(level, ranks): &(u8, Ranks)| -> (f64, usize) {
            let held = held.get(&level).into_iter().flatten();
            let parts = of(level).zip(held).map(|((_, span), held)| {
                let me = judge.me.with_perks(Perks {
                    skills: Skills::Fixed(ranks),
                    ..judge.me.perks.clone()
                });
                judge.worth_as(&me, held, span.scenes, span.minute)
            });
            let all: Vec<f64> = parts.collect();
            (all.iter().sum(), all.len())
        };
        let found = parallel::map(threads, &wanted, asked);
        Answers {
            calls: found.iter().map(|(_, calls)| calls).sum(),
            worth: wanted
                .into_iter()
                .zip(found.into_iter().map(|(worth, _)| worth))
                .collect(),
        }
    }

    pub fn of(&self, level: u8, ranks: Ranks) -> f64 {
        self.worth.get(&(level, ranks)).copied().unwrap_or(0.0)
    }

    pub fn sum(&self, course: &Course, keys: &[usize]) -> f64 {
        let all = walk(course, keys).into_iter();
        all.map(|(level, ranks)| self.of(level, ranks)).sum()
    }
}
