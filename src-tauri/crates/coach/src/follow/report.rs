//! What `coach follow` finds, as the app and whoever looks closer read it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::account::{Account, Figure, Sided};
use super::kinds::Kind;
use super::side::{taught, Side, Taught, LANES};
use super::told::{Spot, Told};
use super::untried::{unproven, Unproven};
use super::verdict::Verdict;

/// The kinds of effect of a thing.
type KindsOf<'a> = &'a dyn Fn(u32) -> Vec<Kind>;

/// A lane with a smaller part of a champion's decisions than this is nobody's lane for it.
const OWN_LANE: f64 = 0.1;

/// Matches won in a hundred by those who did as the engine says over those who did as most people do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Said {
    pub wins: f64,
    /// Half the width of the interval that holds the truth 19 times in 20.
    pub margin: f64,
    pub matches: usize,
}

impl From<Figure> for Said {
    fn from(one: Figure) -> Said {
        Said {
            wins: one.mean,
            margin: one.margin,
            matches: one.matches,
        }
    }
}

/// A champion in a lane. The figures are those of its items; the verdict asks for its runes too.
#[derive(Clone, Debug, Default, Serialize)]
pub struct OfLane {
    pub verdict: Verdict,
    #[serde(flatten)]
    pub said: Said,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runes_wins: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runes_margin: Option<f64>,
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

/// What is brought to a match, each question asked once a match.
#[derive(Clone, Debug, Default)]
pub struct Brought {
    pub keystones: Vec<Told>,
    /// The keystone and the second tree together.
    pub pages: Vec<Told>,
    pub spells: Vec<Told>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub at: String,
    pub patch: String,
    pub matches: usize,
    pub total: Said,
    pub tiers: BTreeMap<String, Said>,
    pub champions: BTreeMap<String, BTreeMap<&'static str, OfLane>>,
    /// How many champions, each in the lane it is seen in most, come to each verdict.
    pub verdicts: BTreeMap<&'static str, usize>,
    pub items: Side,
    pub runes: BTreeMap<&'static str, Side>,
}

/// The lanes each champion plays, the one it plays most first.
fn lanes(all: &[Told]) -> BTreeMap<&str, Vec<usize>> {
    let mut seen: BTreeMap<&str, BTreeMap<usize, usize>> = BTreeMap::new();
    for one in all {
        let lanes = seen.entry(&one.spot.champion).or_default();
        *lanes.entry(one.spot.lane).or_default() += 1;
    }
    let own = |lanes: BTreeMap<usize, usize>| {
        let all: usize = lanes.values().sum();
        let mut own: Vec<(usize, usize)> = lanes
            .into_iter()
            .map(|(lane, count)| (count, lane))
            .collect();
        own.retain(|(count, _)| *count as f64 >= OWN_LANE * all as f64);
        own.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        own.into_iter().map(|(_, lane)| lane).collect()
    };
    seen.into_iter()
        .map(|(champion, lanes)| (champion, own(lanes)))
        .collect()
}

/// One champion in one lane, by all that was told of its items and of its keystones.
fn of_lane(
    (items, sided): (&[Told], &Sided),
    (runes, keyed): (&[Told], &Sided),
    here: impl Fn(&Spot) -> bool,
) -> OfLane {
    let bought = sided.account(&here);
    let brought = keyed.account(&here);
    let unproven = [unproven(items, &here), unproven(runes, &here)];
    let untried = unproven.iter().any(Unproven::is);
    let taught_items = taught(items, &here);
    let step = |&step: &usize| (step, sided.account(|spot| here(spot) && spot.step == step));
    OfLane {
        verdict: Verdict::both(
            Verdict::of(&brought.wins),
            Verdict::of(&bought.wins),
            untried,
        ),
        said: bought.wins.into(),
        runes_wins: brought.wins.known.then_some(brought.wins.mean),
        runes_margin: brought.wins.known.then_some(brought.wins.margin),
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

impl Report {
    /// `kinds` tells the kinds of effect of an item and of a rune.
    pub fn new(
        (at, patch): (String, String),
        items: &[Told],
        brought: &Brought,
        kinds: (KindsOf, KindsOf),
    ) -> Report {
        let whole = |_: &Told| true;
        let sided = Sided::new(items, whole);
        let keyed = Sided::new(&brought.keystones, whole);
        let mut champions: BTreeMap<String, BTreeMap<&'static str, OfLane>> = BTreeMap::new();
        let mut verdicts: BTreeMap<&'static str, usize> =
            Verdict::ALL.iter().map(|one| (one.name(), 0)).collect();
        for (champion, own) in lanes(items) {
            for (n, lane) in own.into_iter().enumerate() {
                let here = |spot: &Spot| spot.champion == champion && spot.lane == lane;
                let told = of_lane((items, &sided), (&brought.keystones, &keyed), here);
                if n == 0 {
                    *verdicts.entry(told.verdict.name()).or_default() += 1;
                }
                champions
                    .entry(champion.to_string())
                    .or_default()
                    .insert(LANES[lane], told);
            }
        }
        let tiers: BTreeSet<&str> = items.iter().map(|one| one.tier.as_str()).collect();
        let tier = |tier: &str| {
            let of = Sided::new(items, |one| one.tier == tier).account(|_| true);
            (tier.to_string(), Said::from(of.wins))
        };
        let side = |all: &[Told], sided: &Sided| Side::new(all, sided, kinds.1);
        let of = |all: &[Told]| side(all, &Sided::new(all, whole));
        let games: BTreeSet<u32> = items.iter().map(|one| one.game).collect();
        let bought = Side::new(items, &sided, kinds.0);
        Report {
            at,
            patch,
            matches: games.len(),
            total: bought.all.wins.into(),
            tiers: tiers.into_iter().map(tier).collect(),
            champions,
            verdicts,
            items: bought,
            runes: BTreeMap::from([
                ("keystones", side(&brought.keystones, &keyed)),
                ("pages", of(&brought.pages)),
                ("spells", of(&brought.spells)),
            ]),
        }
    }
}
