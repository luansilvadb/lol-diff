//! Whether the engine says too much of a kind of effect, whatever thing has it.

use std::collections::BTreeMap;

use super::account::{round, Figure};
use super::compared::Decisions;
use super::excess::{is, noise, won, Excess};
use super::kinds::{Kind, KINDS};
use super::told::Told;
use crate::matches::regress;

/// The kinds of effect of every thing that was taken.
type Known = BTreeMap<u32, Vec<Kind>>;

/// The same for the kinds of effect, side by side: most items have more than one.
pub(super) fn by_kind(
    sides: &[Decisions; 2],
    said: fn(&Told) -> Option<f64>,
    rate: f64,
    kinds: &dyn Fn(u32) -> Vec<Kind>,
) -> Vec<Excess> {
    let [asked, every] = sides;
    let mut known = Known::new();
    for one in every.all.iter().chain(&asked.all) {
        known.entry(one.pick).or_insert_with(|| kinds(one.pick));
    }
    let marks = |one: &Told| {
        let mut out = [0.0; KINDS];
        for kind in &known[&one.pick] {
            out[*kind as usize] = is(*kind != Kind::Plain);
        }
        out
    };
    let wins = regress(&every.level(|one| Some((marks(one), won(one)))));
    let worth = regress(&asked.level(|one| Some((marks(one), said(one)?))));
    let one = |kind: Kind| {
        let has = |one: &&&Told| known[&one.pick].contains(&kind);
        let there: Vec<&&Told> = every.all.iter().filter(has).collect();
        let wins = Figure::told(wins[kind as usize], there.iter().map(|one| one.game));
        let wins = wins.trusted(there.len());
        let said = worth[kind as usize].mean;
        Excess {
            id: 0,
            kinds: vec![kind],
            taken: there.len(),
            said: round(said),
            over: round(said * rate - wins.mean),
            wins,
            holds: false,
        }
    };
    let mut out: Vec<Excess> = Kind::ALL[..KINDS - 1]
        .iter()
        .map(|&kind| one(kind))
        .collect();
    out.push(plain(sides, said, rate, &known));
    out.sort_by(|a, b| b.over.total_cmp(&a.over));
    out
}

/// Things with none of those effects, against all that have one. They are looked at by themselves:
/// beside the other kinds they would only say the same again.
fn plain(
    [asked, every]: &[Decisions; 2],
    said: fn(&Told) -> Option<f64>,
    rate: f64,
    known: &Known,
) -> Excess {
    let is_plain = |one: &Told| known[&one.pick].contains(&Kind::Plain);
    let mark = |one: &Told| [is(is_plain(one))];
    let there: Vec<&&Told> = every.all.iter().filter(|one| is_plain(one)).collect();
    let [wins] = regress(&every.level(|one| Some((mark(one), won(one)))));
    let [said] = regress(&asked.level(|one| Some((mark(one), said(one)?))));
    let wins = Figure::told(wins, there.iter().map(|one| one.game));
    let wins = wins.trusted(there.len().min(every.all.len() - there.len()));
    Excess {
        id: 0,
        kinds: vec![Kind::Plain],
        taken: there.len(),
        said: round(said.mean),
        over: round(said.mean * rate - wins.mean),
        wins,
        holds: false,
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
