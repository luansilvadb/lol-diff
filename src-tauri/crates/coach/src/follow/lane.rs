//! What is said of one champion in one lane: of its items, of its runes and of both together.

use std::collections::BTreeMap;

use serde::Serialize;

use super::account::{Account, Figure, Sided};
use super::side::{taught, Taught};
use super::told::{Spot, Told};
use super::untried::{unproven, Unproven};
use super::verdict::Verdict;

/// The figures are only there where they were measured, those without a name of the items.
#[derive(Clone, Debug, Default, Serialize)]
pub struct OfLane {
    /// Of both together, which is what the app shows.
    pub verdict: Verdict,
    /// Of each by itself: either can be answered while the other is still being measured.
    pub items_verdict: Verdict,
    pub runes_verdict: Verdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wins: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,
    pub matches: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runes_wins: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runes_margin: Option<f64>,
    pub runes_matches: usize,
    /// The engine tells it something that next to nobody did.
    pub untried: bool,
    pub items: Account,
    pub runes: Account,
    pub unproven: [Unproven; 2],
    pub steps: BTreeMap<usize, Account>,
    /// What is told and made at each step, and the keystones.
    pub taught: BTreeMap<usize, Vec<Taught>>,
    pub keystones: Vec<Taught>,
}

/// The verdict and the figures of one of the two.
fn part(wins: &Figure, unproven: &Unproven) -> (Verdict, Option<f64>, Option<f64>) {
    let verdict = match unproven.is() {
        true => Verdict::Measuring,
        false => Verdict::of(wins),
    };
    (
        verdict,
        wins.known.then_some(wins.mean),
        wins.known.then_some(wins.margin),
    )
}

/// One champion in one lane, by all that was told of its items and of its keystones.
pub(super) fn of_lane(
    (items, sided): (&[Told], &Sided),
    (runes, keyed): (&[Told], &Sided),
    here: impl Fn(&Spot) -> bool,
) -> OfLane {
    let bought = sided.account(&here);
    let brought = keyed.account(&here);
    let unproven = [unproven(items, &here), unproven(runes, &here)];
    let untried = unproven.iter().any(Unproven::is);
    let (items_verdict, wins, margin) = part(&bought.wins, &unproven[0]);
    let (runes_verdict, runes_wins, runes_margin) = part(&brought.wins, &unproven[1]);
    let taught_items = taught(items, &here);
    let step = |&step: &usize| (step, sided.account(|spot| here(spot) && spot.step == step));
    OfLane {
        verdict: Verdict::both(
            Verdict::of(&brought.wins),
            Verdict::of(&bought.wins),
            untried,
        ),
        items_verdict,
        runes_verdict,
        wins,
        margin,
        matches: bought.wins.matches,
        runes_wins,
        runes_margin,
        runes_matches: brought.wins.matches,
        untried,
        items: bought,
        runes: brought,
        unproven,
        steps: taught_items.keys().map(step).collect(),
        taught: taught_items,
        keystones: taught(runes, &here)
            .into_values()
            .next()
            .unwrap_or_default(),
    }
}
