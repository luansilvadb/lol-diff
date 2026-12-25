//! The ten of a match at one minute, and everything they fight then: the scenes a recommendation
//! is made of, with the weights `advisor` gives them.

use advisor::economy::income::gold_at;
use advisor::{scene_weights, Situation, Threat};
use combat::{simulate, Fighter, Scene, SimError};

use super::deeds::{Deeds, Ring};
use crate::book::Book;
use crate::future::Actor;
use crate::judge::{approach, escape, hunters, reach, threats, MOST_THREATS};
use crate::known::LANES;
use crate::signals::usual_towers;

/// Who fights in each lane, by place in the team: teams stand in the order of `LANES`.
const IN_LANE: [&[usize]; 4] = [&[0], &[1], &[2], &[3, 4]];

/// The enemies as `advisor` hears of them: how far ahead, and how likely to get to `me`.
fn about(book: &Book, me: &Fighter, enemies: &[Fighter], leads: &[f64]) -> Vec<Threat> {
    let away = escape(me);
    let near = |enemy: &Fighter| {
        let usual = book.usual_approach();
        usual.map_or(0.5, |(far, off)| reach(approach(enemy), away, far, off))
    };
    let all = enemies.iter().zip(leads);
    all.map(|(enemy, &lead)| Threat {
        lead,
        reach: near(enemy),
    })
    .collect()
}

/// What each enemy counts for in the encounters of `me`, weighed as `judge::hunt` does it. Always
/// with the model as it is: it goes by margins, and a knob that only says what the end of a fight
/// is worth would seem to change what people do in it, which matches can tell nothing about.
fn finders(
    me: &Fighter,
    enemies: &[Fighter],
    about: &[Threat],
    hunting: &[f64],
) -> Result<Vec<f64>, String> {
    let one = std::slice::from_ref;
    let margin = |enemy| simulate(Scene::Encounter, one(me), one(enemy)).map(|o| o.margin);
    let margins: Result<Vec<f64>, SimError> = enemies.iter().map(margin).collect();
    let margins = margins.map_err(|e| e.to_string())?;
    let chances: Vec<f64> = about.iter().map(|threat| threat.reach).collect();
    let shares = threats(&margins, &chances, MOST_THREATS);
    let anyway = 1.0 - hunting.iter().sum::<f64>();
    let both = hunting.iter().zip(shares);
    Ok(both.map(|(hunt, share)| hunt + anyway * share).collect())
}

pub(super) struct Moment {
    /// With a team around, and alone: what only helps company does nothing then.
    joined: [Vec<Fighter>; 2],
    alone: [Vec<Fighter>; 2],
    /// What each enemy counts for in the encounters of each player.
    found: [Vec<Vec<f64>>; 2],
    /// Lane, encounter and team fight for each player.
    scenes: [Vec<[f64; 3]>; 2],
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
        let leads = [0, 1].map(|side: usize| -> Vec<f64> {
            let lead = |a: &Actor| a.player.earned - gold_at(a.lane, minute);
            teams[side].iter().map(lead).collect()
        });
        let mut found = [Vec::new(), Vec::new()];
        let mut scenes = [Vec::new(), Vec::new()];
        for side in 0..2 {
            let (ours, others) = (&leads[side], &leads[1 - side]);
            for (me, lane) in alone[side].iter().zip(LANES) {
                let about = about(book, me, &alone[1 - side], others);
                let hunting = hunters(lane, minute, minute, &about);
                found[side].push(finders(me, &alone[1 - side], &about, &hunting)?);
                let situation = Situation {
                    towers_down: usual_towers(minute),
                    gold_lead: ours.iter().sum::<f64>() - others.iter().sum::<f64>(),
                    threats: about,
                    enemy_items: 0,
                };
                scenes[side].push(scene_weights(lane, minute, &situation, minute));
            }
        }
        Ok(Moment {
            joined: [bodies(0, false)?, bodies(1, false)?],
            alone,
            found,
            scenes,
        })
    }

    /// Adds what everyone does at this minute to `deeds`, by side and place in the team.
    pub fn fight(&self, ring: &Ring, deeds: &mut [[Deeds; 5]; 2]) -> Result<(), SimError> {
        let whole: &[usize] = &[0, 1, 2, 3, 4];
        self.meet(ring, Scene::TeamFight, whole, deeds)?;
        for lane in IN_LANE {
            self.meet(ring, Scene::Lane, lane, deeds)?;
        }
        for side in 0..2 {
            for me in 0..5 {
                self.found(ring, side, me, deeds)?;
            }
        }
        Ok(())
    }

    /// The same places of both teams against each other.
    fn meet(
        &self,
        ring: &Ring,
        scene: Scene,
        places: &[usize],
        deeds: &mut [[Deeds; 5]; 2],
    ) -> Result<(), SimError> {
        let from = if places.len() == 1 {
            &self.alone
        } else {
            &self.joined
        };
        let team = |side: usize| -> Vec<Fighter> {
            let there = places.iter().filter_map(|&at| from[side].get(at));
            there.cloned().collect()
        };
        let fought = ring(scene, &team(0), &team(1))?;
        let index = if scene == Scene::Lane { 0 } else { 2 };
        for side in 0..2 {
            for (&at, done) in places.iter().zip(&fought.sides[side]) {
                deeds[side][at].add(done, self.scenes[side][at][index]);
            }
        }
        Ok(())
    }

    /// The enemies who find `me` alone.
    fn found(
        &self,
        ring: &Ring,
        side: usize,
        me: usize,
        deeds: &mut [[Deeds; 5]; 2],
    ) -> Result<(), SimError> {
        let mine = std::slice::from_ref(&self.alone[side][me]);
        let others = self.alone[1 - side].iter().zip(&self.found[side][me]);
        for (enemy, (fighter, share)) in others.enumerate().filter(|(_, (_, share))| **share > 0.0)
        {
            let fight = ring(Scene::Encounter, mine, std::slice::from_ref(fighter))?;
            // `advisor` counts the encounters of a player whoever found whom, and here each one
            // comes up twice: once for the one found and once for the one who came.
            let times = self.scenes[side][me][1] * share / 2.0;
            deeds[side][me].add(&fight.sides[0][0], times);
            deeds[1 - side][enemy].add(&fight.sides[1][0], times);
        }
        Ok(())
    }
}
