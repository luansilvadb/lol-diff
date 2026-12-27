//! What is said of a champion: whether the engine already does better than people, and only where both
//! what it brings to a match and what it buys there were proven.

use serde::Serialize;

use super::account::Figure;

/// Half an interval as wide as this around nothing is a tie, in matches of a hundred.
const TIE: f64 = 3.0;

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
