//! One real fight put on the field: who was there, what they had, and how it ended.

use std::cmp::Ordering;

use advisor::{Kind, Lane};
use combat::{Fighter, Scene};

use super::field::{Field, Found};
use super::record::{Clash, Standing};
use crate::book::Book;
use crate::facts::often::kind;
use crate::future::{Actor, Seen};

/// Nearer than this to the place of the fight is there, whoever is credited with what.
const NEAR: f64 = 1800.0;

/// Who counts as having been in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    /// Whoever did something or stood near. Closest to what happened, but the side that won is
    /// credited with more people: a survivor of the other who killed nobody is not told.
    Fought,
    /// Only whoever stood near: a rougher guess, and the same one for both sides.
    Near,
}

impl There {
    fn holds(self, one: &Standing) -> bool {
        !one.down && (one.far < NEAR || self == There::Fought && one.fought)
    }
}

/// Someone who was there and the finished things they held.
#[derive(Clone, Debug)]
pub struct Held {
    pub champion: String,
    pub lane: Lane,
    pub items: Vec<u32>,
}

/// A fight told by what a guess may know of it. Side 0 is always the first team of the match.
#[derive(Clone, Debug)]
pub struct Bout {
    pub game: u32,
    pub tier: String,
    pub minute: f64,
    pub people: [Vec<Held>; 2],
    /// Sums over those who were there.
    pub gold: [f64; 2],
    pub levels: [f64; 2],
    /// What the simulator says the fight costs side 1 more than side 0, in seconds.
    pub margin: f64,
    /// People each side loses: as simulated, and as it happened.
    pub falls: [f64; 2],
    pub fell: [f64; 2],
}

impl Bout {
    /// Side 0 lost fewer people.
    pub fn won(&self) -> bool {
        self.fell[0] < self.fell[1]
    }

    /// Pairs of people who can meet.
    pub(super) fn pairs(&self) -> f64 {
        let [one, two] = self.people.each_ref().map(Vec::len);
        one.min(two).max(1) as f64
    }
}

fn finished(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Finished | Kind::Boots | Kind::BootsUpgrade | Kind::Transformed | Kind::Support
    )
}

/// The fight as `there` sees it, or why it cannot be fought again. What the simulator says of it
/// is still to be filled in.
pub(super) fn bout(book: &Book, clash: &Clash, there: There) -> Result<(Bout, Field), String> {
    let deaths = clash.deaths();
    if clash.tower {
        return Err("a tower took part".to_string());
    }
    if deaths[0] == deaths[1] {
        return Err("both sides lost as many".to_string());
    }
    let sides = [0, 1].map(|side| -> Vec<&Standing> {
        let there = |p: &&Standing| p.team == side && there.holds(p);
        clash.players.iter().filter(there).collect()
    });
    let sizes = [sides[0].len(), sides[1].len()];
    if sizes.contains(&0) || sizes.iter().any(|&size| size > 5) {
        return Err("nobody on one of the sides".to_string());
    }
    let lane = |one: &Standing| Lane::from_role(&one.lane).ok_or("a lane nobody knows".to_string());
    let everyone = sides.iter().flatten().map(|one| lane(one));
    let lanes = everyone.collect::<Result<Vec<Lane>, String>>()?;
    let found = match sizes[0].cmp(&sizes[1]) {
        Ordering::Less => Found::First,
        Ordering::Greater => Found::Second,
        Ordering::Equal => Found::Either,
    };
    // Only in an encounter does it matter which side is told first.
    let (scene, found) = match kind(sizes, &lanes, clash.minute) {
        advisor::Scene::Lane => (Scene::Lane, Found::First),
        advisor::Scene::Encounter => (Scene::Encounter, found),
        advisor::Scene::Teamfight => (Scene::TeamFight, Found::First),
    };
    let fighter = |one: &Standing, alone: bool| -> Result<Fighter, String> {
        let seen = Seen {
            champion: &one.champion,
            lane: lane(one)?,
            minute: clash.minute,
            level: one.level,
            gold: one.gold,
            items: &one.items,
            keystone: one.keystone,
            spells: &one.spells,
        };
        let actor = Actor::seen(book, &seen);
        let body = book.body(&actor, clash.minute, alone);
        let body = body.ok_or("a champion no sheet describes")?;
        Ok(body.with(&actor.held_at(book, clash.minute)))
    };
    let team = |side: &Vec<&Standing>| -> Result<Vec<Fighter>, String> {
        side.iter()
            .map(|one| fighter(one, side.len() == 1))
            .collect()
    };
    let field = Field {
        scene,
        found,
        sides: [team(&sides[0])?, team(&sides[1])?],
    };
    let held = |one: &&Standing| -> Result<Held, String> {
        let done = |id: &u32| {
            book.catalog
                .get(*id)
                .is_some_and(|item| finished(item.kind))
        };
        Ok(Held {
            champion: one.champion.clone(),
            lane: lane(one)?,
            items: one.items.iter().copied().filter(done).collect(),
        })
    };
    let people = |side: &Vec<&Standing>| side.iter().map(held).collect::<Result<Vec<_>, _>>();
    let sum = |of: fn(&Standing) -> f64| {
        [0, 1].map(|side: usize| sides[side].iter().map(|one| of(one)).sum::<f64>())
    };
    let bout = Bout {
        game: clash.game,
        tier: clash.tier.clone(),
        minute: clash.minute,
        people: [people(&sides[0])?, people(&sides[1])?],
        gold: sum(|one| one.gold),
        levels: sum(|one| f64::from(one.level)),
        margin: 0.0,
        falls: [0.0; 2],
        fell: deaths.map(f64::from),
    };
    Ok((bout, field))
}
