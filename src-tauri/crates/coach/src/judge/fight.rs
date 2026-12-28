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
    /// What this fight came to with me as I was: the rest of it never changes. Only kept for
    /// whoever asks to (`How::duels`).
    seen: Mutex<Vec<(Fighter, f64)>>,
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
            seen: Mutex::new(Vec::new()),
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
        let run = || {
            self.with(me, |mine, theirs| {
                ring.margin(self.scene, &self.sides, mine, theirs)
            })
        };
        // A duel is kept by `How::duels`, from match to match.
        let duel = self.allies.is_empty() && self.theirs.len() == 1;
        if duel || ring.how.duels.is_none() {
            return run();
        }
        let found = self.seen.lock().ok().and_then(|seen| {
            let same = seen.iter().find(|(one, _)| one == me);
            same.map(|&(_, margin)| margin)
        });
        found.unwrap_or_else(|| {
            let margin = run();
            if let Ok(mut seen) = self.seen.lock() {
                seen.push((me.clone(), margin));
            }
            margin
        })
    }

    /// The same fight with nobody in my place: none, where I was all my side had.
    pub fn without(&self, ring: &Ring) -> f64 {
        if self.alone() {
            return 0.0;
        }
        ring.margin(self.scene, &self.sides, &self.allies, &self.theirs)
    }
}

#[cfg(test)]
mod tests {
    use combat::SimError;

    use super::super::ring::How;
    use super::*;

    fn fight(allies: usize) -> Fight {
        let team = |many: usize| vec![Fighter::default(); many];
        let sides = Sides {
            allies: (0..allies).collect(),
            enemies: vec![1],
            finds: false,
        };
        Fight::new(Scene::TeamFight, sides, 1.0, team(allies), team(1))
    }

    fn ring(how: &How) -> Ring {
        let people = ["Ally", "Enemy"].map(str::to_string).to_vec();
        Ring::new(how.clone(), "Me".to_string(), people)
    }

    #[test]
    fn without_me_a_side_that_was_only_me_does_not_fight() {
        let how = How::default();
        assert_eq!(fight(0).without(&ring(&how)), 0.0);
        assert_eq!(how.refused.list(), []);
        fight(1).without(&ring(&how));
        assert_eq!(how.refused.list(), [], "with an ally there is somebody");
    }

    #[test]
    fn a_fight_refused_with_people_on_both_sides_is_still_told() {
        let how = How {
            simulator: |_, _, _| Err(SimError::NotANumber),
            ..How::default()
        };
        fight(1).margin(&Fighter::default(), &ring(&how));
        fight(1).without(&ring(&how));
        assert_eq!(how.refused.count(), 2);
        let told = how.refused.list();
        assert!(told.iter().all(|one| one.theirs == ["Enemy"]), "{told:?}");
    }
}
