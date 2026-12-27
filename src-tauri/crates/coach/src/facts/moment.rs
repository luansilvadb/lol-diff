//! The ten of a match at one minute, and everything they fight then: the very fights a
//! recommendation for each of them is made of, as often as `advisor` says they come up.

use advisor::economy::income::gold_at;
use combat::{simulate, Fighter, Scene, SimError};

use super::deeds::{Deeds, Ring};
use super::own::{own, Own};
use crate::book::Book;
use crate::future::Actor;

pub(super) struct Moment {
    /// With a team around, and alone: what only helps company does nothing then.
    joined: [Vec<Fighter>; 2],
    alone: [Vec<Fighter>; 2],
    /// The fights of each player.
    own: [Vec<Vec<Own>>; 2],
}

/// How each enemy, alone, fares against `me`. Always with the model as it is: a knob that only
/// says what the end of a fight is worth would seem to change who finds whom, which matches can
/// tell nothing about.
pub(crate) fn margins(me: &Fighter, enemies: &[Fighter]) -> Result<Vec<f64>, String> {
    let one = std::slice::from_ref;
    let margin = |enemy| simulate(Scene::Encounter, one(me), one(enemy)).map(|o| o.margin);
    let all: Result<Vec<f64>, SimError> = enemies.iter().map(margin).collect();
    all.map_err(|e| e.to_string())
}

impl Moment {
    pub fn new(book: &Book, teams: &[Vec<Actor>; 2], minute: f64) -> Result<Moment, String> {
        let bodies = |side: usize, alone: bool| -> Result<Vec<Fighter>, String> {
            let body = |actor: &Actor| {
                let held = actor.held_at(book, minute);
                Some(book.body(actor, minute, alone)?.with(&held))
            };
            let all: Option<Vec<Fighter>> = teams[side].iter().map(body).collect();
            all.ok_or_else(|| "a champion no sheet describes".to_string())
        };
        let alone = [bodies(0, true)?, bodies(1, true)?];
        let mut all = [Vec::new(), Vec::new()];
        for side in 0..2 {
            let enemies = &teams[1 - side];
            let lead = |a: &Actor| a.player.earned - gold_at(a.lane, minute);
            let leads: Vec<f64> = enemies.iter().map(lead).collect();
            for (place, me) in alone[side].iter().enumerate() {
                let margins = margins(me, &alone[1 - side])?;
                all[side].push(own(place, &margins, &leads, minute, book.usual()));
            }
        }
        Ok(Moment {
            joined: [bodies(0, false)?, bodies(1, false)?],
            alone,
            own: all,
        })
    }

    fn team(&self, side: usize, places: &[usize]) -> Vec<Fighter> {
        let from = if places.len() == 1 {
            &self.alone
        } else {
            &self.joined
        };
        let there = places.iter().filter_map(|&at| from[side].get(at));
        there.cloned().collect()
    }

    /// Adds what everyone does each minute to `deeds`, by side and place in the team, and to
    /// `scenes`, by kind of fight, with how many fights that is.
    pub fn fight(
        &self,
        ring: &Ring,
        deeds: &mut [[Deeds; 5]; 2],
        scenes: &mut [(Deeds, f64); 3],
    ) -> Result<(), SimError> {
        for side in 0..2 {
            for (place, fights) in self.own[side].iter().enumerate() {
                for fight in fights {
                    let mine = self.team(side, &fight.mine);
                    let theirs = self.team(1 - side, &fight.theirs);
                    // Whoever finds the other is the second side for `combat`.
                    let fought = if fight.finds {
                        ring(fight.scene, &theirs, &mine)?
                    } else {
                        ring(fight.scene, &mine, &theirs)?
                    };
                    let done = &fought.sides[usize::from(fight.finds)][0];
                    deeds[side][place].add(done, fight.often);
                    let index = match fight.scene {
                        Scene::Lane => 0,
                        Scene::Encounter => 1,
                        Scene::TeamFight => 2,
                    };
                    scenes[index].0.add(done, fight.often);
                    scenes[index].1 += fight.often;
                }
            }
        }
        Ok(())
    }
}
