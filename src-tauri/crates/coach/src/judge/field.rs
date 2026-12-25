//! Puts everyone but me on the field at one minute, and tells who fights whom.

use std::collections::BTreeMap;

use advisor::Lane;
use combat::{Fighter, Scene};

use super::fight::{Fight, Sides};
use super::MatchJudge;
use crate::future::Actor;

/// Fights with what each one counts for.
pub(super) type Shared = Vec<(Sides, f64)>;

pub(super) struct Field<'a, 'b> {
    pub judge: &'a MatchJudge<'b>,
    pub minute: f64,
}

/// Lanes fought two against two.
fn partner(lane: Lane) -> Option<Lane> {
    match lane {
        Lane::Bottom => Some(Lane::Support),
        Lane::Support => Some(Lane::Bottom),
        _ => None,
    }
}

/// Counts equal fights of the line-ups once, with the share they have together.
fn merged(all: Shared) -> BTreeMap<Sides, f64> {
    let mut out = BTreeMap::new();
    for (sides, share) in all {
        *out.entry(sides).or_insert(0.0) += share;
    }
    out
}

impl Field<'_, '_> {
    fn person(&self, at: usize) -> &Actor {
        &self.judge.party.people[at]
    }

    pub fn fighter(&self, at: usize, alone: bool) -> Option<Fighter> {
        let actor = self.person(at);
        let body = self.judge.book.body(actor, self.minute, alone)?;
        Some(body.with(&actor.held_at(self.judge.book, self.minute)))
    }

    pub fn fights(&self, scene: Scene, all: Shared) -> Vec<Fight> {
        let team = |ids: &[usize], alone: bool| -> Vec<Fighter> {
            let there = ids.iter().filter_map(|&at| self.fighter(at, alone));
            there.collect()
        };
        let fight = |(sides, share): (Sides, f64)| {
            let allies = team(&sides.allies, false);
            let theirs = team(&sides.enemies, sides.enemies.len() == 1);
            Fight::new(scene, sides, share, allies, theirs)
        };
        merged(all).into_iter().map(fight).collect()
    }

    /// Me and whoever shares my lane against whoever is in it.
    pub fn lane(&self) -> Shared {
        let mine = self.judge.me.lane;
        let lanes: Vec<Lane> = [mine].into_iter().chain(partner(mine)).collect();
        let in_lane = |ids: &[usize]| -> Vec<usize> {
            let there = |at: &usize| lanes.contains(&self.person(*at).lane);
            ids.iter().copied().filter(there).collect()
        };
        self.each_lineup(|allies, enemies| Sides {
            allies: in_lane(allies),
            enemies: in_lane(enemies),
        })
    }

    pub fn teams(&self) -> Shared {
        self.each_lineup(|allies, enemies| Sides {
            allies: allies.to_vec(),
            enemies: enemies.to_vec(),
        })
    }

    fn each_lineup(&self, sides: impl Fn(&[usize], &[usize]) -> Sides) -> Shared {
        let lineups = &self.judge.party.lineups;
        let share = 1.0 / lineups.len() as f64;
        let all = lineups.iter();
        all.map(|lineup| (sides(&lineup.allies, &lineup.enemies), share))
            .collect()
    }
}
