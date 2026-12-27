//! The account that uses every decision: whether who left more behind, by what the engine says, won
//! less, whatever they made.

use serde::Serialize;

use super::account::{level, Figure};
use super::told::{spots, Told};

/// Matches won in a hundred for each thing left behind: below zero, whoever left more won less, and the
/// engine tells good purchases from bad ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Loss {
    /// Whether how common the item is was held equal too: who makes a rare one may be a worse player.
    pub common: bool,
    /// For each second of fighting a minute, and for each tenth of what the best was worth.
    pub second: Figure,
    pub tenth: Figure,
}

pub fn loss(all: &[Told], common: bool, keep: impl Fn(&Told) -> bool) -> Loss {
    let numbers = spots(all);
    let kept: Vec<&Told> = all.iter().filter(|one| keep(one)).collect();
    let of = |figure: &dyn Fn(&Told) -> Option<f64>| {
        let figures = |one: &Told| Some(([figure(one)?], 100.0 * f64::from(u8::from(one.won))));
        let rows = level(&kept, common, figures, |one| numbers[&one.spot]);
        Figure::of(&rows).trusted(rows.len())
    };
    Loss {
        common,
        second: of(&Told::lost),
        tenth: of(&|one| Some(10.0 * one.lost_share()?)),
    }
}
