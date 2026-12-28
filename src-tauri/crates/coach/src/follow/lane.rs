//! What is said of one champion in one lane: of its items, of its runes and of both together.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::account::{Account, Figure, Sided, LEAST};
use super::side::{taught, Taught};
use super::told::{Spot, Told};
use super::untried::{unproven, Unproven};
use super::verdict::Verdict;

/// The figures are only there where they were measured, or where neither of the two differs from most
/// people; those without a name are of the items.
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

/// The matches looked at, where in every one the engine goes for what most people do: there is
/// nothing to compare then. Fewer than `LEAST` do not say so.
fn alike(all: &[Told], here: &impl Fn(&Spot) -> bool) -> Option<usize> {
    let mut games = BTreeSet::new();
    for one in all.iter().filter(|one| here(&one.spot)) {
        if one.best != one.usual {
            return None;
        }
        games.insert(one.game);
    }
    (games.len() >= LEAST).then_some(games.len())
}

/// What one of the two says for the verdict of both: with nothing to compare it holds nothing back.
fn says(wins: &Figure, alike: Option<usize>) -> Verdict {
    alike.map_or_else(|| Verdict::of(wins), |_| Verdict::Ties)
}

/// The verdict and the figures of one of the two.
fn part(
    wins: &Figure,
    unproven: &Unproven,
    alike: Option<usize>,
) -> (Verdict, Option<f64>, Option<f64>) {
    let verdict = match unproven.is() {
        true => Verdict::Measuring,
        false => says(wins, alike),
    };
    (
        verdict,
        wins.known.then_some(wins.mean),
        wins.known.then_some(wins.margin),
    )
}

/// The matches behind an answer: those of the items, or of what carries it where they have no figure.
fn behind(verdict: Verdict, [bought, brought]: [&Figure; 2], alike: Option<usize>) -> usize {
    match (bought.known, brought.known) {
        (false, true) if verdict != Verdict::Measuring => brought.matches,
        (false, false) if verdict != Verdict::Measuring => alike.unwrap_or(0),
        _ => bought.matches,
    }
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
    let same = [alike(items, &here), alike(runes, &here)];
    let (items_verdict, mut wins, mut margin) = part(&bought.wins, &unproven[0], same[0]);
    let (runes_verdict, mut runes_wins, mut runes_margin) =
        part(&brought.wins, &unproven[1], same[1]);
    let both = [says(&brought.wins, same[1]), says(&bought.wins, same[0])];
    let verdict = Verdict::both(both[0], both[1], untried);
    // Where neither differs, following the engine is doing what most people do: not a difference
    // that was not measured, but none at all.
    if same.iter().all(Option::is_some) {
        [wins, margin, runes_wins, runes_margin] = [Some(0.0); 4];
    }
    let matches = behind(verdict, [&bought.wins, &brought.wins], same[0]);
    let taught_items = taught(items, &here);
    let step = |&step: &usize| (step, sided.account(|spot| here(spot) && spot.step == step));
    OfLane {
        verdict,
        items_verdict,
        runes_verdict,
        wins,
        margin,
        matches,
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
