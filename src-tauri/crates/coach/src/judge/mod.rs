//! Answers how many seconds of fighting a set of items is worth in this match: the others are
//! put in place once for every minute asked about, and only my items change.

mod credit;
mod field;
mod fight;
mod recall;
mod ring;
mod roster;
mod stage;
mod threat;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use advisor::{paired, Held, Judge, Scene};

pub(crate) use credit::credited;
pub(crate) use fight::Fight;
pub use recall::Duels;
pub use ring::Refusal;
pub(crate) use ring::{How, Ring};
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
    ring: Ring,
    /// By the bits of the minute: the advisor asks about a few fixed ones.
    stages: Mutex<BTreeMap<u64, Arc<OnceLock<Arc<Stage<'a>>>>>>,
    /// The match with the enemies buying what is as good for them.
    elsewhere: Option<Box<MatchJudge<'a>>>,
    /// The match with me as strong as is usual by now, when I am not.
    usual: Option<Box<MatchJudge<'a>>>,
}

impl<'a> MatchJudge<'a> {
    pub fn new(book: &'a Book<'a>, me: Actor, party: Party, how: How) -> Self {
        let people = party.people.iter().map(|one| one.champion.clone());
        let ring = Ring::new(how, me.champion.clone(), people.collect());
        MatchJudge {
            book,
            me,
            party,
            ring,
            stages: Mutex::new(BTreeMap::new()),
            elsewhere: None,
            usual: None,
        }
    }

    /// Tells what else the enemies may buy.
    pub fn or(mut self, other: Option<Party>) -> Self {
        let how = &self.ring.how;
        let other =
            other.map(|party| MatchJudge::new(self.book, self.me.clone(), party, how.clone()));
        self.elsewhere = other.map(Box::new);
        self
    }

    /// Tells what the match is like with the gold and the level that are usual by now.
    pub fn against_usual(mut self, other: Option<MatchJudge<'a>>) -> Self {
        self.usual = other.map(Box::new);
        self
    }

    pub fn as_usual(&self) -> &MatchJudge<'a> {
        self.usual.as_deref().unwrap_or(self)
    }

    /// The same match with me as `me` is.
    pub fn with_me(self, me: Actor) -> Self {
        let other = self.elsewhere.map(|other| other.party);
        MatchJudge::new(self.book, me, self.party, self.ring.how).or(other)
    }

    pub fn ring(&self) -> &Ring {
        &self.ring
    }

    /// The field at `minute`, built the first time it is asked for.
    pub fn stage(&self, minute: f64) -> Arc<Stage<'a>> {
        let place = match self.stages.lock() {
            Ok(mut stages) => stages.entry(minute.to_bits()).or_default().clone(),
            Err(_) => Arc::default(),
        };
        // Others who ask for the same one wait while a thread builds it; those who ask for another
        // minute do not.
        let built = place.get_or_init(|| Arc::new(Stage::new(self, minute)));
        built.clone()
    }

    /// What `held` is worth a minute at `minute`, each scene coming up as often as `weights` says.
    pub fn worth(&self, held: &Held, weights: [f64; 3], minute: f64) -> f64 {
        let scenes = Scene::ALL.iter().zip(counted(weights));
        scenes
            .filter(|(_, counted)| *counted)
            .map(|(&scene, _)| scene.of(&weights) * self.margin(held, scene, minute))
            .sum()
    }

    /// `worth` for me with other runes, spells or ranks, told by scene. Whoever is in the fights
    /// stays the same.
    pub fn scenes_as(&self, me: &Actor, held: &Held, weights: [f64; 3], minute: f64) -> [f64; 3] {
        let stage = self.stage(minute);
        let margins = stage.margins_as(me, self.book, held, counted(weights), &self.ring);
        paired(margins, weights, |margin, weight| margin * weight)
    }

    pub fn worth_as(&self, me: &Actor, held: &Held, weights: [f64; 3], minute: f64) -> f64 {
        self.scenes_as(me, held, weights, minute).iter().sum()
    }

    /// What my being there changes in a team fight at `minute`, holding what I usually do.
    pub fn presence(&self, minute: f64) -> f64 {
        let stage = self.stage(minute);
        let held = self.me.held_at(self.book, minute);
        let there = stage.margin(&held, Scene::Teamfight, &self.ring);
        let fights = Scene::Teamfight.of(&stage.fights).iter();
        let without = fights.map(|fight| fight.share * fight.without(&self.ring));
        there - without.sum::<f64>()
    }

    /// Fights the simulator would not run; anything but 0 is a fault in a sheet.
    pub fn refused(&self) -> usize {
        self.ring.how.refused.count()
    }
}

impl Judge for MatchJudge<'_> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        let stage = self.stage(minute);
        stage.margin(held, scene, &self.ring)
    }

    fn elsewhere(&self) -> Option<&dyn Judge> {
        let other = self.elsewhere.as_deref()?;
        Some(other)
    }

    fn usual(&self) -> Option<&dyn Judge> {
        let other = self.usual.as_deref()?;
        Some(other)
    }

    fn stopped(&self) -> bool {
        self.ring.how.stop.pulled()
    }
}
