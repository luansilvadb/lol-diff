//! The call for one match.

use fighters::Sheets;
use serde::{Deserialize, Serialize};

use super::settle::settle_perks;
use crate::effort::Effort;
use crate::known::Match;
use crate::problem::Problem;
use crate::typical::Typical;

/// Times the page is chosen: for the usual purchases, and again for those the first page leads to.
/// The README shows that a third time changes nothing.
const PASSES: usize = 2;
/// A page the game accepts, with the two spells.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    /// The trees, the keystone's first.
    pub trees: [u32; 2],
    /// The keystone, the other three of its tree by row, and the two of the second tree by row.
    pub runes: Vec<u32>,
    /// One of each row.
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
}

/// What to bring to a match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerkAdvice {
    pub page: Page,
    /// Seconds of fighting a minute, over the whole match, that it brings over the same shards and
    /// spells with no rune at all.
    pub gain: f64,
    /// Where that comes from: lane trades, encounters, team fights, and what no fight
    /// shows (gold, speed, health in the lane).
    pub parts: [f64; 4],
    /// The best page with another keystone, and how many seconds a minute behind it is.
    pub second: Option<(Page, f64)>,
    /// Runes of the page that do something nobody could weigh: vision, towers and the like. Those
    /// that do nothing else are only there to fill it.
    pub unseen: Vec<u32>,
    /// The purchases it was chosen for.
    pub order: Vec<u32>,
    /// Questions asked to the judge.
    pub calls: usize,
}

/// The runes, shards and spells to bring to this match. `None` when no sheet describes my
/// champion. The same match always gets the same answer.
pub fn advise_perks_with(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<PerkAdvice> {
    try_advise_perks(sheets, typical, known, effort).ok()
}

/// `advise_perks_with`, telling why when there is no answer.
pub fn try_advise_perks(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Result<PerkAdvice, Problem> {
    let mut all = settle_perks(sheets, typical, known, effort, PASSES).ok_or(Problem::NoSheet)?;
    effort.stop.unless(all.pop().unwrap_or_default())
}
