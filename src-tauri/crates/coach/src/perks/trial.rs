//! What a page and a pair of spells are worth over a whole match, each asked about once.

use std::collections::{BTreeMap, BTreeSet};

use advisor::{outlook, Held, Situation, Span};

use super::outside::{outside, Moment};
use super::page::Loadout;
use super::teleport::teleport;
use super::TELEPORT;
use crate::future::{Actor, Perks};
use crate::judge::MatchJudge;
use crate::parallel;
use crate::tested::Allowed;

/// Seconds a minute, over the whole match.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Value {
    /// By `Scene::index`.
    pub scenes: [f64; 3],
    pub outside: f64,
    /// What the page has to be ahead by for how rare it is.
    pub doubt: f64,
}

impl Value {
    /// What the fights and the rest say of it.
    pub fn proven(&self) -> f64 {
        self.scenes.iter().sum::<f64>() + self.outside
    }

    /// What it is chosen by.
    pub fn total(&self) -> f64 {
        self.proven() - self.doubt
    }

    fn add(&mut self, other: &Value) {
        for (sum, more) in self.scenes.iter_mut().zip(other.scenes) {
            *sum += more;
        }
        self.outside += other.outside;
        self.doubt += other.doubt;
    }
}

pub(crate) type Known = BTreeMap<Loadout, Value>;

/// A stretch of the match, with what I hold in it.
struct Stretch {
    span: Span,
    held: Held,
    /// What Teleport brings a minute.
    teleport: f64,
}

pub(crate) struct Trial<'a, 'b> {
    pub judge: &'a MatchJudge<'b>,
    stretches: Vec<Stretch>,
    allowed: Allowed<'b>,
    threads: usize,
    known: Known,
    /// Questions asked to the judge.
    pub calls: usize,
}

fn with(me: &Actor, loadout: &Loadout) -> Actor {
    me.with_perks(Perks {
        runes: loadout.runes.clone(),
        shards: loadout.shards.clone(),
        spells: loadout.spells.clone(),
        ..me.perks.clone()
    })
}

impl<'a, 'b> Trial<'a, 'b> {
    /// `cuts` are the minutes the match is cut at.
    pub fn new(
        judge: &'a MatchJudge<'b>,
        situation: &Situation,
        cuts: &[f64],
        threads: usize,
    ) -> Self {
        let me = &judge.me;
        let now = me.player.minute;
        let spans: Vec<(Span, Held)> = outlook(me.lane, now, situation, cuts)
            .into_iter()
            .map(|span| (span, me.held_at(judge.book, span.minute)))
            .collect();
        let speeds = spans.iter().map(|(span, held)| {
            let body = judge.book.body(me, span.minute, false);
            (
                *span,
                body.map_or(0.0, |body| body.with(held).stats.move_speed),
            )
        });
        let speeds: Vec<(Span, f64)> = speeds.collect();
        let teleport = teleport(judge, situation, &speeds);
        let all = spans.into_iter().zip(teleport);
        let stretches = all.map(|((span, held), teleport)| Stretch {
            span,
            held,
            teleport,
        });
        Trial {
            judge,
            stretches: stretches.collect(),
            allowed: Allowed::to_me(judge),
            threads,
            known: BTreeMap::new(),
            calls: 0,
        }
    }

    fn at(&self, loadout: &Loadout, stretch: &Stretch) -> Value {
        let Stretch { span, held, .. } = stretch;
        let (book, minute) = (self.judge.book, span.minute);
        let me = with(&self.judge.me, loadout);
        let scenes = self.judge.scenes_as(&me, held, span.scenes, minute);
        let mut beyond = 0.0;
        if let Some(body) = book.body(&me, minute, false) {
            let now = Moment {
                minute,
                held,
                stats: &body.with(held).stats,
                fights: span.scenes.iter().sum::<f64>() / span.weight,
            };
            beyond += outside(book, &me, &now);
        }
        if loadout.spells.contains(&TELEPORT) {
            beyond += stretch.teleport;
        }
        let allowed = &self.allowed;
        let keystone = loadout.keystone().map(|id| allowed.keystone_cost(id));
        let doubt = keystone.unwrap_or(0.0)
            + allowed.spells_cost(&loadout.spells)
            + allowed.shards_cost(&loadout.shards);
        Value {
            scenes,
            outside: span.weight * beyond,
            doubt: span.weight * doubt,
        }
    }

    /// Asks about all of these that were not asked about yet.
    pub fn learn(&mut self, wanted: &[Loadout]) {
        let new: BTreeSet<&Loadout> = wanted
            .iter()
            .filter(|loadout| !self.known.contains_key(loadout))
            .collect();
        let this = &*self;
        let asked: Vec<(&Loadout, &Stretch)> = new
            .into_iter()
            .flat_map(|loadout| this.stretches.iter().map(move |one| (loadout, one)))
            .collect();
        let answers = parallel::map(self.threads, &asked, |(loadout, stretch)| {
            this.at(loadout, stretch)
        });
        let told: Vec<&Loadout> = asked.into_iter().map(|(loadout, _)| loadout).collect();
        self.calls += told.len();
        for (loadout, value) in told.into_iter().zip(answers) {
            self.known.entry(loadout.clone()).or_default().add(&value);
        }
    }

    /// What these are worth in the piece of the match that counts most, and nowhere else.
    pub fn glance(&mut self, wanted: &[Loadout]) -> Vec<f64> {
        self.calls += wanted.len();
        let this = &*self;
        let weight = |one: &&Stretch| one.span.weight;
        let all = this.stretches.iter();
        let Some(heaviest) = all.max_by(|a, b| weight(a).total_cmp(&weight(b))) else {
            return vec![0.0; wanted.len()];
        };
        parallel::map(self.threads, wanted, |one| this.at(one, heaviest).total())
    }

    /// All that was learned, for whoever looks at the same loadouts again.
    pub fn into_known(self) -> Known {
        self.known
    }

    /// Of a loadout already learned.
    pub fn value(&self, loadout: &Loadout) -> Value {
        self.known.get(loadout).copied().unwrap_or_default()
    }
}
