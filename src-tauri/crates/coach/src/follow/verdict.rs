//! What is said of a champion: whether the engine already does better than people, and only where both
//! what it brings to a match and what it buys there were proven.

use std::collections::BTreeMap;

use serde::Serialize;

use super::account::{Figure, LEAST};
use super::report::Brought;
use super::told::Told;

/// Half an interval as wide as this around nothing is a tie, in matches of a hundred.
const TIE: f64 = 3.0;

/// What could be told apart of a champion in each lane, as the two sides of it: against and with the
/// engine for the keystone, the page and the spells, and for the lesser runes, which it chooses none
/// of, those who took the two most taken of a row.
pub fn sides(of: &Brought) -> Vec<[usize; 2]> {
    let mut three: BTreeMap<(usize, usize), [usize; 2]> = BTreeMap::new();
    for (question, all) in [&of.keystones, &of.pages, &of.spells]
        .into_iter()
        .enumerate()
    {
        for (lane, with) in all
            .iter()
            .filter_map(|one| Some((one.spot.lane, Told::sided(one)?)))
        {
            three.entry((question, lane)).or_default()[usize::from(with)] += 1;
        }
    }
    let mut rows: BTreeMap<(usize, usize), BTreeMap<u32, usize>> = BTreeMap::new();
    for one in &of.lesser {
        let row = rows.entry((one.spot.lane, one.spot.step)).or_default();
        *row.entry(one.pick).or_default() += 1;
    }
    let two = |runes: BTreeMap<u32, usize>| {
        let mut most: Vec<usize> = runes.into_values().collect();
        most.sort_unstable_by(|a, b| b.cmp(a));
        let mut most = most.into_iter();
        [most.next().unwrap_or(0), most.next().unwrap_or(0)]
    };
    three
        .into_values()
        .chain(rows.into_values().map(two))
        .collect()
}

/// Whether asking about more matches of a champion can still bring it a figure: some lane has, at the
/// rate so far, a fair chance of `LEAST` on each side with all the matches there are. A tie asks for
/// thousands, so there is no stopping short of them. Who won is not looked at: going on until the
/// figure pleases would be choosing it.
pub fn worth_asking(
    sides: impl IntoIterator<Item = [usize; 2]>,
    asked: usize,
    in_all: usize,
) -> bool {
    // Half of what is needed, since so few say little of the rate.
    let near = |[against, with]: [usize; 2]| 2 * against.min(with) * in_all >= LEAST * asked;
    asked < in_all && (asked == 0 || sides.into_iter().any(near))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Passes,
    Ties,
    Loses,
    /// Nothing is proven yet.
    #[default]
    Measuring,
}

impl Verdict {
    pub const ALL: [Verdict; 4] = [
        Verdict::Passes,
        Verdict::Ties,
        Verdict::Loses,
        Verdict::Measuring,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Verdict::Passes => "passes",
            Verdict::Ties => "ties",
            Verdict::Loses => "loses",
            Verdict::Measuring => "measuring",
        }
    }

    /// Of one account by itself.
    pub fn of(wins: &Figure) -> Verdict {
        match wins {
            one if one.mean - one.margin > 0.0 => Verdict::Passes,
            one if one.mean + one.margin < 0.0 => Verdict::Loses,
            one if one.margin <= TIE => Verdict::Ties,
            _ => Verdict::Measuring,
        }
    }

    /// Of a champion, by its runes and its items. `untried` is that something the engine tells it to
    /// take first was made by nobody: then nothing is proven, however good the rest looks.
    pub fn both(runes: Verdict, items: Verdict, untried: bool) -> Verdict {
        use Verdict::{Loses, Measuring, Passes, Ties};
        match (runes, items) {
            _ if untried => Measuring,
            (Loses, _) | (_, Loses) => Loses,
            (Measuring, _) | (_, Measuring) => Measuring,
            (Ties, Ties) => Ties,
            (Passes | Ties, Passes | Ties) => Passes,
        }
    }
}
