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

/// Seconds a minute, over the whole match.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Value {
    /// By `Scene::index`.
    pub scenes: [f64; 3],
    pub outside: f64,
}

impl Value {
    pub fn total(&self) -> f64 {
        self.scenes.iter().sum::<f64>() + self.outside
    }

    fn add(&mut self, other: &Value) {
        for (sum, more) in self.scenes.iter_mut().zip(other.scenes) {
            *sum += more;
        }
        self.outside += other.outside;
    }
}

pub(crate) struct Trial<'a, 'b> {
    pub judge: &'a MatchJudge<'b>,
    spans: Vec<(Span, Held)>,
    /// What Teleport brings a minute in each span.
    teleport: Vec<f64>,
    threads: usize,
    known: BTreeMap<Loadout, Value>,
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
        Trial {
            teleport: teleport(judge, situation, &speeds),
            judge,
            spans,
            threads,
            known: BTreeMap::new(),
            calls: 0,
        }
    }

    fn at(&self, loadout: &Loadout, place: usize) -> Value {
        let (span, held) = &self.spans[place];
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
            beyond += self.teleport[place];
        }
        Value {
            scenes,
            outside: span.weight * beyond,
        }
    }

    /// Asks about all of these that were not asked about yet.
    pub fn learn(&mut self, wanted: &[Loadout]) {
        let new: BTreeSet<&Loadout> = wanted
            .iter()
            .filter(|loadout| !self.known.contains_key(loadout))
            .collect();
        let places = 0..self.spans.len();
        let asked: Vec<(&Loadout, usize)> = new
            .into_iter()
            .flat_map(|loadout| places.clone().map(move |place| (loadout, place)))
            .collect();
        let this = &*self;
        let answers = parallel::map(self.threads, &asked, |(loadout, place)| {
            this.at(loadout, *place)
        });
        self.calls += asked.len();
        for ((loadout, _), value) in asked.into_iter().zip(answers) {
            self.known.entry(loadout.clone()).or_default().add(&value);
        }
    }

    /// What these are worth in the piece of the match that counts most, and nowhere else.
    pub fn glance(&mut self, wanted: &[Loadout]) -> Vec<f64> {
        let weight = |place: &usize| self.spans[*place].0.weight;
        let heaviest = (0..self.spans.len()).max_by(|a, b| weight(a).total_cmp(&weight(b)));
        let Some(place) = heaviest else {
            return vec![0.0; wanted.len()];
        };
        self.calls += wanted.len();
        let this = &*self;
        parallel::map(self.threads, wanted, |one| this.at(one, place).total())
    }

    /// Of a loadout already learned.
    pub fn value(&self, loadout: &Loadout) -> Value {
        self.known.get(loadout).copied().unwrap_or_default()
    }
}
