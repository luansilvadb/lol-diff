//! Where the engine says too much: what each thing people take is worth to the engine over what else
//! there was in the same decision, against how many more matches it won.

use std::collections::BTreeMap;

use serde::Serialize;

use super::account::{round, Figure};
use super::compared::{Compared, Decisions};
use super::effects::{by_kind, parted};
use super::kinds::Kind;
use super::many::mark;
use super::told::Told;
use crate::matches::{regress, Row};

/// Things looked at together, so that everything held equal is only worked out once for all.
const TOGETHER: usize = 15;

/// An item, a rune or a kind of effect.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Excess {
    /// 0 for a kind of effect.
    pub id: u32,
    pub kinds: Vec<Kind>,
    /// Times it was taken, among those the matches won are counted in.
    pub taken: usize,
    /// Seconds a minute the engine makes of it over what others took there (`Compared`).
    pub said: f64,
    /// Matches won in a hundred over those others.
    pub wins: Figure,
    /// How many more matches the engine makes of it than there were.
    pub over: f64,
    /// Whether `over` is still more than chance once all the things are counted: where not, nothing
    /// is answered of this one. Kinds of effect are not marked.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub holds: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Excesses {
    /// Matches in a hundred that a second a minute is taken for.
    pub rate: f64,
    /// The most exaggerated first.
    pub things: Vec<Excess>,
    pub kinds: Vec<Excess>,
    /// Of how far `over` goes from one thing to another beyond chance: the part that goes with the
    /// kind of effect, and the part of each thing by itself.
    pub by_kind: f64,
    pub by_thing: f64,
}

pub(super) fn won(one: &Told) -> f64 {
    100.0 * f64::from(u8::from(one.won))
}

pub(super) fn is(yes: bool) -> f64 {
    f64::from(u8::from(yes))
}

/// One figure of `rows` against the outcome.
fn alone<const N: usize>(rows: &[Row<N>], at: usize) -> Vec<Row<1>> {
    let one = |row: &Row<N>| Row {
        game: row.game,
        group: row.group,
        figures: [row.figures[at]],
        won: row.won,
    };
    rows.iter().map(one).collect()
}

/// Matches in a hundred for a second, so that what the engine says goes as far from one thing to another
/// as the matches they won do beyond chance. It only turns one into the other: whether the engine is
/// right is not asked, or a wrong one would have nothing to answer for.
fn spread(things: &[Excess]) -> f64 {
    let all: f64 = things
        .iter()
        .map(|one| one.taken as f64)
        .sum::<f64>()
        .max(1.0);
    let far = |of: &dyn Fn(&Excess) -> f64| {
        let mean = |of: &dyn Fn(&Excess) -> f64| {
            let each = things.iter().map(|one| one.taken as f64 * of(one));
            each.sum::<f64>() / all
        };
        let middle = mean(of);
        mean(&|one| (of(one) - middle).powi(2))
    };
    let chance = things.iter().map(|one| one.taken as f64 * noise(one));
    let won = far(&|one| one.wins.mean) - chance.sum::<f64>() / all;
    let said = far(&|one| one.said);
    if said > 0.0 {
        (won.max(0.0) / said).sqrt()
    } else {
        0.0
    }
}

/// The part of the square of a figure that is chance.
pub(super) fn noise(one: &Excess) -> f64 {
    (one.wins.margin / 1.96).powi(2)
}

/// How often each thing was taken.
fn times(all: &Decisions) -> BTreeMap<u32, usize> {
    let mut out = BTreeMap::new();
    for one in &all.all {
        *out.entry(one.pick).or_default() += 1;
    }
    out
}

/// Each of `listed` with what the engine says of it, the doubt of that, and the matches it won.
fn things(
    [asked, every]: &[Decisions; 2],
    said: fn(&Told) -> Option<f64>,
    listed: &[u32],
    kinds: &dyn Fn(u32) -> Vec<Kind>,
) -> (Vec<Excess>, Vec<f64>) {
    let bought = times(every);
    let (mut out, mut doubts) = (Vec::new(), Vec::new());
    for some in listed.chunks(TOGETHER) {
        let marks = |one: &Told| {
            let mut out = [0.0; TOGETHER];
            let each = out.iter_mut().zip(some);
            each.for_each(|(out, id)| *out = is(one.pick == *id));
            out
        };
        let wins = every.level(|one| Some((marks(one), won(one))));
        let worth = asked.level(|one| Some((marks(one), said(one)?)));
        for (at, &id) in some.iter().enumerate() {
            let [said] = regress(&alone(&worth, at));
            doubts.push(said.doubt);
            out.push(Excess {
                id,
                kinds: kinds(id),
                taken: bought.get(&id).copied().unwrap_or(0),
                said: round(said.mean),
                wins: Figure::of(&alone(&wins, at)),
                ..Excess::default()
            });
        }
    }
    (out, doubts)
}

/// `excesses` of what was asked about at least `least` times. `kinds` tells those of a thing, and
/// `rate` how many matches in a hundred a second is taken for at the least.
pub fn excesses(
    compared: Compared,
    rate: f64,
    least: usize,
    kinds: impl Fn(u32) -> Vec<Kind>,
) -> Excesses {
    let sides = compared.sides();
    // What the engine never valued cannot be said too much or too little of: it would come out as 0.
    let listed: Vec<u32> = times(&sides[0])
        .into_iter()
        .filter(|&(_, times)| times >= least)
        .map(|(id, _)| id)
        .collect();
    let (mut things, doubts) = things(&sides, compared.said, &listed, &kinds);
    let rate = rate.max(spread(&things));
    let over = |one: &mut Excess| one.over = round(one.said * rate - one.wins.mean);
    things.iter_mut().for_each(over);
    mark(&mut things, &doubts, rate);
    things.sort_by(|a, b| b.over.total_cmp(&a.over).then(a.id.cmp(&b.id)));
    let of_kinds = by_kind(&sides, compared.said, rate, &kinds);
    let (by_kind, by_thing) = parted(&things, &of_kinds);
    Excesses {
        rate: round(rate),
        things,
        kinds: of_kinds,
        by_kind,
        by_thing,
    }
}
