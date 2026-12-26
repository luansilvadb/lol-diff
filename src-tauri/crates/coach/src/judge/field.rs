//! Puts everyone but me on the field at one minute, and tells who fights whom.

use std::collections::BTreeMap;

use advisor::{encounters, Lane, Met};
use combat::{Fighter, Scene};

use super::fight::{Fight, Sides};
use super::roster::{meetings, met_by, team_fights, Meeting};
use super::threat::hunting;
use super::MatchJudge;
use crate::future::Actor;

/// Fights with what each one counts for.
type Shared = Vec<(Sides, f64)>;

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
    fn person(&self, at: usize) -> Option<&Actor> {
        self.judge.party.people.get(at)
    }

    fn fighter(&self, at: usize, alone: bool) -> Option<Fighter> {
        let actor = self.person(at)?;
        let body = self.judge.book.body(actor, self.minute, alone)?;
        Some(body.with(&actor.held_at(self.judge.book, self.minute)))
    }

    /// Those with somebody to fight. Whoever has no sheet cannot be there, and a fight against
    /// nobody would count as a fault in the sheets of those who can.
    fn fights(&self, scene: Scene, all: Shared) -> Vec<Fight> {
        let team = |ids: &[usize], alone: bool| -> Vec<Fighter> {
            let there = ids.iter().filter_map(|&at| self.fighter(at, alone));
            there.collect()
        };
        let fight = |(sides, share): (Sides, f64)| {
            let theirs = team(&sides.enemies, sides.enemies.len() == 1);
            if theirs.is_empty() {
                return None;
            }
            let allies = team(&sides.allies, false);
            Some(Fight::new(scene, sides, share, allies, theirs))
        };
        merged(all).into_iter().filter_map(fight).collect()
    }

    /// Me and whoever shares my lane against whoever is in it.
    pub fn lane(&self) -> Vec<Fight> {
        let mine = self.judge.me.lane;
        let lanes: Vec<Lane> = [mine].into_iter().chain(partner(mine)).collect();
        let in_lane = |ids: &[usize]| -> Vec<usize> {
            let there = |at: &usize| {
                let person = self.person(*at);
                person.is_some_and(|person| lanes.contains(&person.lane))
            };
            ids.iter().copied().filter(there).collect()
        };
        let lineups = &self.judge.party.lineups;
        let share = 1.0 / lineups.len().max(1) as f64;
        let all = lineups.iter().map(|lineup| {
            let sides = Sides {
                allies: in_lane(&lineup.allies),
                enemies: in_lane(&lineup.enemies),
                finds: false,
            };
            (sides, share)
        });
        self.fights(Scene::Lane, all.collect())
    }

    /// From places in a line-up to people.
    fn seated(&self, all: Vec<Meeting>) -> Shared {
        let lineups = &self.judge.party.lineups;
        let of = |ids: &[usize], places: &[usize]| -> Vec<usize> {
            let mut there: Vec<usize> =
                places.iter().filter_map(|&p| ids.get(p).copied()).collect();
            // One order whoever was picked first: the same fight is then asked once.
            there.sort_unstable();
            there
        };
        let sides = |meeting: Meeting| {
            let lineup = lineups.get(meeting.lineup)?;
            let sides = Sides {
                allies: of(&lineup.allies, &meeting.allies),
                enemies: of(&lineup.enemies, &meeting.enemies),
                finds: meeting.finds,
            };
            Some((sides, meeting.share))
        };
        all.into_iter().filter_map(sides).collect()
    }

    pub fn teams(&self) -> Vec<Fight> {
        let lineups = self.judge.party.lineups.len();
        let all = team_fights(lineups, self.judge.me.lane, self.minute);
        self.fights(Scene::TeamFight, self.seated(all))
    }

    /// `me` holds what I usually do by then, so the enemies who find me do not move with the items
    /// being weighed.
    pub fn encounters(&self, me: &Fighter) -> Vec<Fight> {
        let (party, player) = (&self.judge.party, &self.judge.me.player);
        let often = |at: usize| {
            let person = self.person(at);
            person.map_or_else(Met::default, |person| met_by(person.lane, self.minute))
        };
        let meet = |at: usize| -> Met {
            let sides = Sides {
                enemies: vec![at],
                ..Sides::default()
            };
            let alone = self.fights(Scene::Encounter, vec![(sides, 1.0)]);
            let ring = &self.judge.ring;
            let margin: f64 = alone.iter().map(|fight| fight.margin(me, ring)).sum();
            hunting(often(at), margin)
        };
        let mut known: BTreeMap<usize, Met> = BTreeMap::new();
        let mut enemies = Vec::new();
        for lineup in &party.lineups {
            let ids = lineup.enemies.iter();
            enemies.push(
                ids.map(|&at| *known.entry(at).or_insert_with(|| meet(at)))
                    .collect(),
            );
        }
        let allies = party
            .lineups
            .iter()
            .map(|lineup| lineup.allies.iter().map(|&at| often(at)).collect());
        let allies: Vec<Vec<Met>> = allies.collect();
        let mine = |leads: &[f64]| encounters(player.lane, player.minute, leads, self.minute);
        let all = meetings(&mine(&[]), &mine(&party.leads()), &allies, &enemies);
        self.fights(Scene::Encounter, self.seated(all))
    }
}
