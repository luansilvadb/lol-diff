//! One fight of a scene, with everyone in place but me.

use std::sync::Mutex;

use combat::{Fighter, Scene};

use super::ring::Ring;

/// Who is in a fight, by their place in `Party::people`. I am in all of them.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Sides {
    pub allies: Vec<usize>,
    pub enemies: Vec<usize>,
    /// My side is the one that finds the other, not the one found.
    pub finds: bool,
}

pub(crate) struct Fight {
    pub scene: Scene,
    pub sides: Sides,
    /// What it counts for in its scene; the shares of a scene add up to 1.
    pub share: f64,
    allies: Vec<Fighter>,
    theirs: Vec<Fighter>,
    /// My team with a free place for me in front. The simulator wants the team in one piece, and
    /// copying four champions for each question would take longer than many a fight: each thread
    /// borrows a team and gives it back.
    teams: Mutex<Vec<Vec<Fighter>>>,
}

impl Fight {
    pub fn new(
        scene: Scene,
        sides: Sides,
        share: f64,
        allies: Vec<Fighter>,
        theirs: Vec<Fighter>,
    ) -> Fight {
        Fight {
            scene,
            sides,
            share,
            allies,
            theirs,
            teams: Mutex::new(Vec::new()),
        }
    }

    /// Alone I am judged without what only helps company.
    pub fn alone(&self) -> bool {
        self.allies.is_empty()
    }

    fn borrow(&self) -> Vec<Fighter> {
        let free = self.teams.lock().ok().and_then(|mut teams| teams.pop());
        free.unwrap_or_else(|| {
            let mut team = Vec::with_capacity(self.allies.len() + 1);
            team.push(Fighter::default());
            team.extend(self.allies.iter().cloned());
            team
        })
    }

    pub fn with<R>(&self, me: &Fighter, run: impl FnOnce(&[Fighter], &[Fighter]) -> R) -> R {
        let mut team = self.borrow();
        if let Some(place) = team.first_mut() {
            place.clone_from(me);
        }
        let answer = run(&team, &self.theirs);
        if let Ok(mut teams) = self.teams.lock() {
            teams.push(team);
        }
        answer
    }

    /// The same fight without the enemy at `person`. `None` when nobody would be left to fight.
    pub fn less(&self, person: usize) -> Option<Fight> {
        let at = self
            .sides
            .enemies
            .iter()
            .position(|&other| other == person)?;
        // Somebody without a sheet is on the list and not on the field.
        if self.theirs.len() != self.sides.enemies.len() || self.theirs.len() == 1 {
            return None;
        }
        let (mut sides, mut theirs) = (self.sides.clone(), self.theirs.clone());
        sides.enemies.remove(at);
        theirs.remove(at);
        Some(Fight::new(
            self.scene,
            sides,
            self.share,
            self.allies.clone(),
            theirs,
        ))
    }

    /// How it goes with `me` there, for my side.
    pub fn margin(&self, me: &Fighter, ring: &Ring) -> f64 {
        self.with(me, |mine, theirs| {
            ring.margin(self.scene, &self.sides, mine, theirs)
        })
    }

    /// The same fight with nobody in my place.
    pub fn without(&self, ring: &Ring) -> f64 {
        ring.margin(self.scene, &self.sides, &self.allies, &self.theirs)
    }
}
