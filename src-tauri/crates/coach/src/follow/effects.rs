//! Whether the engine says too much of a kind of effect, whatever thing has it.

use std::collections::BTreeMap;

use super::account::{level, round, Figure};
use super::excess::{alone, is, noise, won, Excess};
use super::kinds::{Kind, KINDS};
use super::told::Told;
use crate::matches::{regress, Row};

/// The last figure is what the engine says of what was taken.
const WIDE: usize = KINDS + 1;

/// The same for the kinds of effect, side by side: most items have more than one.
pub(super) fn by_kind(
    every: &[&Told],
    rate: f64,
    kinds: &dyn Fn(u32) -> Vec<Kind>,
    group: &dyn Fn(&Told) -> u32,
) -> Vec<Excess> {
    let mut known: BTreeMap<u32, Vec<Kind>> = BTreeMap::new();
    for one in every {
        known.entry(one.pick).or_insert_with(|| kinds(one.pick));
    }
    let figures = |one: &Told| {
        let mut out = [0.0; WIDE];
        for kind in &known[&one.pick] {
            out[*kind as usize] = is(*kind != Kind::Plain);
        }
        out[KINDS] = one.worth_of(one.pick)?;
        Some((out, won(one)))
    };
    let rows = level(every, false, figures, group);
    let narrow = |worth: bool| -> Vec<Row<KINDS>> {
        let one = |row: &Row<WIDE>| Row {
            game: row.game,
            group: row.group,
            figures: std::array::from_fn(|at| row.figures[at]),
            won: if worth { row.figures[KINDS] } else { row.won },
        };
        rows.iter().map(one).collect()
    };
    let (wins, said) = (regress(&narrow(false)), regress(&narrow(true)));
    let one = |kind: Kind| {
        let has = |one: &&&Told| known[&one.pick].contains(&kind);
        let there: Vec<&&Told> = every.iter().filter(has).collect();
        let wins = Figure::told(wins[kind as usize], there.iter().map(|one| one.game));
        let wins = wins.trusted(there.len());
        let said = said[kind as usize].mean;
        Excess {
            id: 0,
            kinds: vec![kind],
            taken: there.len(),
            said: round(said),
            over: round(said * rate - wins.mean),
            wins,
        }
    };
    let mut out: Vec<Excess> = Kind::ALL[..KINDS - 1]
        .iter()
        .map(|&kind| one(kind))
        .collect();
    out.push(plain(every, rate, &known, group));
    out.sort_by(|a, b| b.over.total_cmp(&a.over));
    out
}

/// Things with none of those effects, against all that have one. They are looked at by themselves:
/// beside the other kinds they would only say the same again.
fn plain(
    every: &[&Told],
    rate: f64,
    known: &BTreeMap<u32, Vec<Kind>>,
    group: &dyn Fn(&Told) -> u32,
) -> Excess {
    let is_plain = |one: &Told| known[&one.pick].contains(&Kind::Plain);
    let figures = |one: &Told| Some(([is(is_plain(one)), one.worth_of(one.pick)?], won(one)));
    let rows = level(every, false, figures, group);
    let there: Vec<&&Told> = every.iter().filter(|one| is_plain(one)).collect();
    let [wins] = regress(&alone(&rows, 0, None));
    let [said] = regress(&alone(&rows, 0, Some(1)));
    let wins = Figure::told(wins, there.iter().map(|one| one.game));
    let wins = wins.trusted(there.len().min(every.len() - there.len()));
    Excess {
        id: 0,
        kinds: vec![Kind::Plain],
        taken: there.len(),
        said: round(said.mean),
        over: round(said.mean * rate - wins.mean),
        wins,
    }
}

/// How much of the variance of `over` beyond chance the kinds explain, and what is left to each thing.
pub(super) fn parted(things: &[Excess], kinds: &[Excess]) -> (f64, f64) {
    let of = |thing: &Excess| -> f64 {
        let mine = kinds
            .iter()
            .filter(|kind| kind.kinds[0] != Kind::Plain && thing.kinds.contains(&kind.kinds[0]));
        mine.map(|kind| kind.over).sum()
    };
    let weight = |thing: &Excess| thing.taken as f64;
    let all: f64 = things.iter().map(weight).sum::<f64>().max(1.0);
    let mean = |of: &dyn Fn(&Excess) -> f64| {
        things.iter().map(|one| weight(one) * of(one)).sum::<f64>() / all
    };
    let (middle, said) = (mean(&|one| one.over), mean(&of));
    let whole = mean(&|one| (one.over - middle).powi(2) - noise(one));
    if whole <= 0.0 {
        return (0.0, 0.0);
    }
    let kind = 2.0 * mean(&|one| (one.over - middle) * (of(one) - said))
        - mean(&|one| (of(one) - said).powi(2));
    let kind = (kind / whole).clamp(0.0, 1.0);
    (round(kind), round(1.0 - kind))
}
