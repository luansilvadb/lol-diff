//! Where the engine says too much: what each thing people take is worth to the engine over what others
//! took in its place, against how many more matches it won.

use serde::Serialize;

use super::account::{level, round, Figure};
use super::effects::{by_kind, parted};
use super::kinds::Kind;
use super::told::{spots, Told};
use crate::matches::{regress, Row};

/// Things looked at together, so that everything held equal is only worked out once for all.
const TOGETHER: usize = 15;
/// The last figure is what the engine says of what was taken.
const WIDE: usize = TOGETHER + 1;

/// An item, a rune or a kind of effect.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Excess {
    /// 0 for a kind of effect.
    pub id: u32,
    pub kinds: Vec<Kind>,
    /// Times it was taken.
    pub taken: usize,
    /// Seconds a minute it is worth over what others took there, by the engine.
    pub said: f64,
    /// Matches won in a hundred over those others.
    pub wins: Figure,
    /// How many more matches the engine makes of it than there were.
    pub over: f64,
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

/// One figure of `rows` against the outcome, or against another figure.
pub(super) fn alone<const N: usize>(
    rows: &[Row<N>],
    at: usize,
    other: Option<usize>,
) -> Vec<Row<1>> {
    let one = |row: &Row<N>| Row {
        game: row.game,
        group: row.group,
        figures: [row.figures[at]],
        won: other.map_or(row.won, |other| row.figures[other]),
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

/// `excesses` of what is taken at least `least` times. `kinds` tells those of a thing, and `rate` how many
/// matches in a hundred a second is taken for at the least.
pub fn excesses(
    all: &[Told],
    rate: f64,
    least: usize,
    kinds: impl Fn(u32) -> Vec<Kind>,
) -> Excesses {
    let numbers = spots(all);
    let every: Vec<&Told> = all.iter().collect();
    let group = |one: &Told| numbers[&one.spot];
    // What the engine never valued cannot be said too much or too little of: it would come out as 0.
    let valued = all.iter().filter(|one| one.worth_of(one.pick).is_some());
    let mut ids: Vec<u32> = valued.map(|one| one.pick).collect();
    ids.sort_unstable();
    let taken: Vec<(u32, usize)> = ids
        .chunk_by(|a, b| a == b)
        .map(|run| (run[0], run.len()))
        .collect();
    let taken: Vec<(u32, usize)> = taken
        .into_iter()
        .filter(|(_, times)| *times >= least)
        .collect();
    let mut things = Vec::new();
    for some in taken.chunks(TOGETHER) {
        let figures = |one: &Told| {
            let mut out = [0.0; WIDE];
            out.iter_mut()
                .zip(some)
                .for_each(|(out, (id, _))| *out = is(one.pick == *id));
            out[TOGETHER] = one.worth_of(one.pick)?;
            Some((out, won(one)))
        };
        let rows = level(&every, false, figures, group);
        for (at, &(id, taken)) in some.iter().enumerate() {
            let wins = Figure::of(&alone(&rows, at, None));
            let [said] = regress(&alone(&rows, at, Some(TOGETHER)));
            things.push(Excess {
                id,
                kinds: kinds(id),
                taken,
                said: round(said.mean),
                over: 0.0,
                wins,
            });
        }
    }
    let rate = rate.max(spread(&things));
    let over = |one: &mut Excess| one.over = round(one.said * rate - one.wins.mean);
    things.iter_mut().for_each(over);
    things.sort_by(|a, b| b.over.total_cmp(&a.over).then(a.id.cmp(&b.id)));
    let of_kinds = by_kind(&every, rate, &kinds, &group);
    let (by_kind, by_thing) = parted(&things, &of_kinds);
    Excesses {
        rate: round(rate),
        things,
        kinds: of_kinds,
        by_kind,
        by_thing,
    }
}
