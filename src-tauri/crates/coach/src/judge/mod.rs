//! Answers how many seconds of fighting a set of items is worth in this match: the others are
//! put in place once for every minute asked about, and only my items change.

mod field;
mod fight;
mod roster;
mod stage;
mod threat;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use advisor::{Held, Judge, Scene};

pub(crate) use fight::{Fight, Simulator};
pub(crate) use roster::{meetings, met_by, team_fights, Meeting};
pub(crate) use stage::Stage;
pub(crate) use threat::hunting;

use crate::book::Book;
use crate::future::Actor;
use crate::lineup::Party;

/// A scene with less than this share of the minute is not worth its fights.
const RARE: f64 = 0.03;

/// By scene, whether it comes up often enough to be asked about.
pub(crate) fn counted(weights: [f64; 3]) -> [bool; 3] {
    let least = RARE * weights.iter().sum::<f64>();
    weights.map(|weight| weight > least)
}

pub(crate) struct MatchJudge<'a> {
    pub book: &'a Book<'a>,
    pub me: Actor,
    pub party: Party,
    simulator: Simulator,
    /// By the bits of the minute: the advisor asks about a few fixed ones.
    stages: Mutex<BTreeMap<u64, Arc<Stage<'a>>>>,
    refused: AtomicUsize,
    /// The match with the enemies buying what is as good for them.
    elsewhere: Option<Box<MatchJudge<'a>>>,
}

impl<'a> MatchJudge<'a> {
    pub fn new(book: &'a Book<'a>, me: Actor, party: Party, simulator: Simulator) -> Self {
        MatchJudge {
            book,
            me,
            party,
            simulator,
            stages: Mutex::new(BTreeMap::new()),
            refused: AtomicUsize::new(0),
            elsewhere: None,
        }
    }

    /// Tells what else the enemies may buy.
    pub fn or(mut self, other: Option<Party>) -> Self {
        let other =
            other.map(|party| MatchJudge::new(self.book, self.me.clone(), party, self.simulator));
        self.elsewhere = other.map(Box::new);
        self
    }

    /// The same match with me as `me` is.
    pub fn with_me(self, me: Actor) -> Self {
        let other = self.elsewhere.map(|other| other.party);
        MatchJudge::new(self.book, me, self.party, self.simulator).or(other)
    }

    pub fn simulator(&self) -> Simulator {
        self.simulator
    }

    /// The field at `minute`, built the first time it is asked for.
    pub fn stage(&self, minute: f64) -> Arc<Stage<'a>> {
        let build = || Arc::new(Stage::new(self, minute, self.simulator));
        // Others wait while one thread builds it, instead of all building the same.
        match self.stages.lock() {
            Ok(mut stages) => stages.entry(minute.to_bits()).or_insert_with(build).clone(),
            Err(_) => build(),
        }
    }

    /// What `held` is worth a minute at `minute`, each scene coming up as often as `weights` says.
    pub fn worth(&self, held: &Held, weights: [f64; 3], minute: f64) -> f64 {
        let scenes = Scene::ALL.iter().zip(counted(weights));
        scenes
            .filter(|(_, counted)| *counted)
            .map(|(&scene, _)| weights[scene.index()] * self.margin(held, scene, minute))
            .sum()
    }

    /// `worth` for me with other runes, spells or ranks, told by scene. Whoever is in the fights
    /// stays the same.
    pub fn scenes_as(&self, me: &Actor, held: &Held, weights: [f64; 3], minute: f64) -> [f64; 3] {
        let stage = self.stage(minute);
        let margins = stage.margins_as(me, self.book, held, counted(weights), self.simulator);
        std::array::from_fn(|scene| margins[scene] * weights[scene])
    }

    pub fn worth_as(&self, me: &Actor, held: &Held, weights: [f64; 3], minute: f64) -> f64 {
        self.scenes_as(me, held, weights, minute).iter().sum()
    }

    /// What my being there changes in a team fight at `minute`, holding what I usually do.
    pub fn presence(&self, minute: f64) -> f64 {
        let stage = self.stage(minute);
        let held = self.me.held_at(self.book, minute);
        let there = stage.margin(&held, Scene::Teamfight, self.simulator, &self.refused);
        let fights = stage.fights[Scene::Teamfight.index()].iter();
        let without = fights.map(|f| f.share * f.without(self.simulator, &self.refused));
        there - without.sum::<f64>()
    }

    /// Fights the simulator would not run; anything but 0 is a fault in a sheet.
    pub fn refused(&self) -> usize {
        self.refused.load(Ordering::Relaxed)
    }
}

impl Judge for MatchJudge<'_> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        let stage = self.stage(minute);
        stage.margin(held, scene, self.simulator, &self.refused)
    }

    fn elsewhere(&self) -> Option<&dyn Judge> {
        let other = self.elsewhere.as_deref()?;
        Some(other)
    }
}
