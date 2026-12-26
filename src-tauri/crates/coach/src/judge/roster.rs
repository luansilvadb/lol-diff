//! Who is in each fight that a scene is averaged over: few and small, as real ones are, and always
//! the same ones, so that two purchases are weighed against the same fights.

use advisor::{encounters, people, scene_weights, Lane, Met, Situation};
use combat::Scene;

/// One of my fights. Everybody goes by their place in the line-up.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Meeting {
    pub scene: Scene,
    pub lineup: usize,
    pub allies: Vec<usize>,
    pub enemies: Vec<usize>,
    /// My side is the one that finds the other.
    pub finds: bool,
    /// What it counts for; the shares of a scene add up to 1.
    pub share: f64,
}

/// Fewer team fights than this leave some of the nine out of all of them.
const TEAM_FIGHTS: usize = 3;
/// Fights of four too rare to be worth a question.
const RARE: f64 = 0.05;

/// `many` places in a row out of `of`, starting at `from` and going round.
fn row(from: usize, many: usize, of: usize) -> Vec<usize> {
    (0..many.min(of)).map(|step| (from + step) % of).collect()
}

/// Real fights are mostly of three or four a side, never the ten at once: as many of each as gives
/// the mean of the minute. Everyone takes turns in them; the top laner, seen in the fewest,
/// is the first to be left out.
pub(crate) fn team_fights(lineups: usize, lane: Lane, minute: f64) -> Vec<Meeting> {
    let fights = lineups.max(TEAM_FIGHTS);
    let fours = (people(minute) - 3.0).clamp(0.0, 1.0);
    let fours = if fours < RARE { 0.0 } else { fours };
    // Teams stand in the order of `LANES`, top first, and I am not one of my allies.
    let after_top = usize::from(lane != Lane::Top);
    let fight = |n: usize| {
        let (four, turn) = (n % 2 == 1, n / 2);
        let (allies, enemies, share) = if four {
            let share = fours / (fights / 2) as f64;
            (row(after_top + turn, 3, 4), row(1 + 2 * turn, 4, 5), share)
        } else {
            let share = (1.0 - fours) / fights.div_ceil(2) as f64;
            let from = after_top + 2 * turn + turn / 2;
            (row(from, 2, 4), row(1 + 3 * turn, 3, 5), share)
        };
        Meeting {
            scene: Scene::TeamFight,
            lineup: n % lineups.max(1),
            allies,
            enemies,
            finds: false,
            share,
        }
    };
    let all = (0..fights).map(fight);
    all.filter(|meeting| meeting.share > 0.0).collect()
}

/// The encounters of someone of this lane, each minute, by kind.
pub(crate) fn met_by(lane: Lane, minute: f64) -> Met {
    let often = scene_weights(lane, minute, &Situation::default(), minute)[1];
    let kinds = encounters(lane, minute, &[], minute);
    Met {
        found: kinds.found.map(|share| share * often),
        finds: kinds.finds.map(|share| share * often),
    }
}

/// Encounters fought. They are a small part of any minute, and each one stands for as much as the
/// others. A prime: stepping through it by any number goes everywhere.
const ENCOUNTERS: usize = 5;

/// The place `part` (0..1) of the way through `weights`; `taken` is not there.
fn at(weights: &[f64], part: f64, taken: Option<usize>) -> Option<usize> {
    let all = weights.iter().enumerate();
    let there = || all.clone().filter(|(one, _)| Some(*one) != taken);
    let target = part * there().map(|(_, weight)| weight).sum::<f64>();
    let mut sum = 0.0;
    let found = there().find(|(_, weight)| {
        sum += *weight;
        sum >= target
    });
    found.or_else(|| there().next_back()).map(|(one, _)| one)
}

/// `n` as a part of the way through, in steps of `step` fifths.
fn part(n: usize, step: usize) -> f64 {
    ((n * step % ENCOUNTERS) as f64 + 0.5) / ENCOUNTERS as f64
}

/// The kinds fought by someone of this lane: whether they find, and which of the three of `Met`.
/// Always the usual ones, whoever is ahead: that only changes what each counts for.
fn kinds(usual: &Met) -> [(bool, usize); ENCOUNTERS] {
    let all = [usual.found, usual.finds].concat();
    std::array::from_fn(|n| {
        let kind = at(&all, part(n, 1), None).unwrap_or(0);
        (kind > 2, kind % 3)
    })
}

/// Encounters of one or two a side. `usual` and `now` are how often mine are of each kind;
/// `allies` and `enemies` how often everyone else is in each, line-up by line-up: whoever is
/// caught alone more often is caught by me more often, and whoever goes hunting more is more often
/// who finds me.
pub(crate) fn meetings(
    usual: &Met,
    now: &Met,
    allies: &[Vec<Met>],
    enemies: &[Vec<Met>],
) -> Vec<Meeting> {
    let kinds = kinds(usual);
    let all = now.all().max(f64::MIN_POSITIVE);
    let meeting = |(n, &(finds, kind)): (usize, &(bool, usize))| {
        let lineup = n % enemies.len().max(1);
        let of = |people: &[Vec<Met>], finds: bool| -> Vec<f64> {
            let there = people.get(lineup).into_iter().flatten();
            let often = there.map(|met| if finds { met.finds } else { met.found });
            let often = often.map(|kinds| kinds.get(kind).copied().unwrap_or(0.0));
            often.collect()
        };
        let (friends, others) = (of(allies, finds), of(enemies, !finds));
        let first = at(&others, part(n, 2), None);
        let two = if finds { kind == 2 } else { kind > 0 };
        let second = first
            .filter(|_| two)
            .and_then(|one| at(&others, part(n, 3), Some(one)));
        let together = if finds { kind > 0 } else { kind == 2 };
        let ally = together.then(|| at(&friends, part(n, 4), None)).flatten();
        let same = kinds.iter().filter(|(other, _)| *other == finds).count();
        let mine = if finds { now.finds } else { now.found };
        Meeting {
            scene: Scene::Encounter,
            lineup,
            allies: ally.into_iter().collect(),
            enemies: first.into_iter().chain(second).collect(),
            finds,
            share: mine.iter().sum::<f64>() / all / same.max(1) as f64,
        }
    };
    kinds.iter().enumerate().map(meeting).collect()
}
