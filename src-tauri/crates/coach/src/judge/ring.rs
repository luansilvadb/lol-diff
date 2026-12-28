//! Where the fights are run: by which simulator, until nobody waits for them, and with a list of
//! those it would not run.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use combat::{simulate, Fighter, Outcome, Scene, SimError};
use serde::{Deserialize, Serialize};

use super::fight::Sides;
use super::recall::Duels;
use crate::effort::Stop;

/// `combat::simulate` or `combat::simulate_steady`.
pub(crate) type Simulator = fn(Scene, &[Fighter], &[Fighter]) -> Result<Outcome, SimError>;

/// How the fights of a question are run. Its copies share the list of what was refused.
#[derive(Clone)]
pub(crate) struct How {
    pub simulator: Simulator,
    pub stop: Stop,
    pub refused: Arc<Refused>,
    /// Set by whoever asks about many matches: no fight is then run twice, where the app never asks
    /// the same one again and keeps nothing.
    pub duels: Option<Duels>,
}

impl Default for How {
    fn default() -> Self {
        How {
            simulator: simulate,
            stop: Stop::default(),
            refused: Arc::default(),
            duels: None,
        }
    }
}

/// A fight the simulator would not run: a fault in the sheet of somebody there.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(default)]
pub struct Refusal {
    /// Champions of the two sides, me first.
    pub mine: Vec<String>,
    pub theirs: Vec<String>,
    pub why: String,
}

/// Different fights remembered: what comes after so many tells nothing new.
const KEPT: usize = 50;

#[derive(Default)]
pub(crate) struct Refused {
    count: AtomicUsize,
    list: Mutex<BTreeSet<Refusal>>,
}

impl Refused {
    pub fn tell(&self, refusal: impl FnOnce() -> Refusal) {
        self.count.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut list) = self.list.lock() {
            if list.len() < KEPT {
                list.insert(refusal());
            }
        }
    }

    pub fn count(&self) -> usize {
        self.count.load(Ordering::Relaxed)
    }

    /// Each different one once.
    pub fn list(&self) -> Vec<Refusal> {
        let list = self.list.lock().map(|list| list.clone());
        list.unwrap_or_default().into_iter().collect()
    }
}

/// The fights of one match.
pub(crate) struct Ring {
    pub how: How,
    /// Me, and everyone in `Party::people`.
    me: String,
    people: Vec<String>,
}

impl Ring {
    pub fn new(how: How, me: String, people: Vec<String>) -> Ring {
        Ring { how, me, people }
    }

    fn refusal(&self, sides: &Sides, why: String) -> Refusal {
        let name = |at: &usize| self.people.get(*at).cloned();
        let me = std::iter::once(self.me.clone());
        Refusal {
            mine: me.chain(sides.allies.iter().filter_map(name)).collect(),
            theirs: sides.enemies.iter().filter_map(name).collect(),
            why,
        }
    }

    /// How much more the fight costs the other side than mine, in the seconds of `combat`. One it
    /// refuses counts for nothing and is told; once nobody waits, none is run.
    pub fn margin(&self, scene: Scene, sides: &Sides, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
        if self.how.stop.pulled() {
            return 0.0;
        }
        let run = self.how.simulator;
        // For `combat` the second side is always the one that finds the first.
        let run = || match sides.finds {
            true => run(scene, theirs, mine).map(|outcome| -outcome.margin),
            false => run(scene, mine, theirs).map(|outcome| outcome.margin),
        };
        let fought = match (&self.how.duels, mine, theirs) {
            (Some(duels), [one], [other]) => duels.recall((scene, sides.finds), [one, other], run),
            _ => run(),
        };
        let why = match fought {
            Ok(margin) if margin.is_finite() => return margin,
            Ok(_) => "it came to no number".to_string(),
            Err(why) => why.to_string(),
        };
        self.how.refused.tell(|| self.refusal(sides, why));
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever a sheet says, `fighters` hands over something that can fight: only from here can a
    /// fight be refused on purpose.
    #[test]
    fn a_refused_fight_is_told_once_by_who_is_in_it() {
        let how = How::default();
        let people = ["Ally", "Enemy"].map(str::to_string).to_vec();
        let ring = Ring::new(how.clone(), "Me".to_string(), people);
        let sides = Sides {
            allies: vec![0, 9],
            enemies: vec![1],
            finds: false,
        };
        for _ in 0..3 {
            assert_eq!(ring.margin(Scene::Lane, &sides, &[], &[]), 0.0);
        }
        assert_eq!(how.refused.count(), 3);
        let told = how.refused.list();
        let fight = told
            .first()
            .map(|one| (one.mine.join(" "), one.theirs.join(" ")));
        assert_eq!(fight, Some(("Me Ally".to_string(), "Enemy".to_string())));
        assert_eq!(told.len(), 1, "{told:?}");
        how.stop.pull();
        ring.margin(Scene::Lane, &sides, &[], &[]);
        assert_eq!(how.refused.count(), 3, "nothing is fought after that");
    }
}
