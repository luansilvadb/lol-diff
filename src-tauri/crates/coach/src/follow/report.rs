//! What `coach follow` finds, as the app and whoever looks closer read it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::account::{Figure, Sided};
use super::compared::Compared;
use super::excess::{excesses, Excesses};
use super::kinds::Kind;
use super::lane::{of_lane, OfLane};
use super::side::{Side, LANES, LEAST};
use super::told::{Spot, Told};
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

/// The last `--whole`, and what it was measured with.
#[derive(Clone, Debug, Default, PartialEq, Serialize, serde::Deserialize)]
pub struct Whole {
    pub patch: String,
    pub engine: String,
    #[serde(flatten)]
    pub found: Agreement,
}

impl Whole {
    /// What it found, for a report of the same patch and the same engine only.
    pub fn of(&self, patch: &str, engine: &str) -> Option<Agreement> {
        ((self.patch.as_str(), self.engine.as_str()) == (patch, engine)).then_some(self.found)
    }
}

/// What is brought to a match, each question asked once a match.
#[derive(Clone, Debug, Default)]
pub struct Brought {
    pub keystones: Vec<Told>,
    /// The keystone and the second tree together.
    pub pages: Vec<Told>,
    pub spells: Vec<Told>,
    /// The lesser runes taken, each in its row of a tree. They are only held against what they win.
    pub lesser: Vec<Told>,
}

/// How often the short account goes for what the whole search goes for (`--whole`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, serde::Deserialize)]
pub struct Agreement {
    pub decisions: usize,
    pub items: usize,
    pub matches: usize,
    pub keystones: usize,
    /// The keystone and the second tree together.
    pub pages: usize,
    pub spells: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    pub at: String,
    pub patch: String,
    /// What tells the engine that answered from any other. The command puts it in.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub engine: String,
    pub matches: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<Said>,
    pub tiers: BTreeMap<String, Said>,
    pub champions: BTreeMap<String, BTreeMap<&'static str, OfLane>>,
    /// How many champions, each in the lane it is seen in most, come to each verdict.
    pub verdicts: BTreeMap<&'static str, usize>,
    pub items: Side,
    pub runes: BTreeMap<&'static str, Side>,
    pub lesser: Excesses,
    /// Of the last `--whole`, where there was one: how far the above speaks of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agreement: Option<Agreement>,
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

impl Report {
    /// `items` are the purchases the engine was asked about and `every` one there is, which only
    /// tells the matches won by each item. `kinds` tells the kinds of effect of an item and of a rune.
    pub fn new(
        (at, patch): (String, String),
        (items, every): (&[Told], &[Told]),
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
            of.wins
                .known
                .then(|| (tier.to_string(), Said::from(of.wins)))
        };
        let side = |all: &[Told], sided: &Sided| Side::new(Compared::brought(all), sided, kinds.1);
        let of = |all: &[Told]| side(all, &Sided::new(all, whole));
        let games: BTreeSet<u32> = items.iter().map(|one| one.game).collect();
        let bought = Side::new(Compared::items(items, every), &sided, kinds.0);
        let keystones = side(&brought.keystones, &keyed);
        let lesser = Compared::brought(&brought.lesser);
        let lesser = excesses(lesser, keystones.excess.rate, LEAST, kinds.1);
        Report {
            at,
            patch,
            engine: String::new(),
            matches: games.len(),
            total: bought.all.wins.known.then(|| bought.all.wins.into()),
            tiers: tiers.into_iter().filter_map(tier).collect(),
            champions,
            verdicts,
            items: bought,
            runes: BTreeMap::from([
                ("keystones", keystones),
                ("pages", of(&brought.pages)),
                ("spells", of(&brought.spells)),
            ]),
            lesser,
            agreement: None,
        }
    }
}
