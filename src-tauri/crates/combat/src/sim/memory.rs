//! What a fighter's abilities and effects remember from step to step.

use super::constants::{MAX_SIDE, WINDOW};
use super::gather::Gathering;
use super::gray::Gray;
use super::late::Late;
use super::nth::Tries;
use super::per_target::Each;
use super::price::Tab;
use super::refill::Refill;
use super::rhythm::Rhythm;
use super::roster::Roster;
use super::shared::Recent;
use crate::model::unit::Unit;

#[derive(Clone, Debug, Default)]
pub(crate) struct CastMemory {
    pub refill: Refill,
    /// The cooldown each enemy keeps of its own, in place of `refill`, where it does.
    pub each: Option<Box<Each>>,
    /// The wait from one stored use to the next, where there is one. Kept apart, because few need it.
    pub turn: Option<Box<Refill>>,
    /// Uses a second it comes out at, while there are any, and how many came out in this step.
    pub pace: f64,
    pub used: f64,
    pub tab: Tab,
    /// What is still to be delivered over time on each enemy, and on the caster's side.
    pub foes: [Burning; MAX_SIDE],
    pub own: Burning,
    /// Empowered basic attacks waiting.
    pub empowered: f64,
    /// Seconds every attack still carries the payload.
    pub lasting: f64,
    /// Seconds of channel still running.
    pub channel: f64,
    /// Seconds in the air this cast still keeps each enemy, which end if its channel does.
    pub tethered: [f64; MAX_SIDE],
    /// Energy or damage a trigger has built up, or whether one of a single time has gone off.
    pub gauge: f64,
    /// The hits a trigger that counts them has seen.
    pub tries: Tries,
    /// Seconds of walking a skill shot is taking from each enemy, and those landed this step.
    pub hold: [f64; MAX_SIDE],
    pub holding: [f64; MAX_SIDE],
    pub missed: f64, // Share of the last use that found nobody, where heals come from hitting.
    pub gray: Gray,
}

/// Uses still to be delivered and the seconds they have left.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Burning {
    pub uses: f64,
    pub left: f64,
}

impl Burning {
    pub fn add(&mut self, uses: f64, seconds: f64) {
        let total = self.uses + uses;
        if uses <= 0.0 {
            return;
        }
        self.left = (self.left * self.uses + seconds * uses) / total;
        self.uses = total;
    }

    /// What `tick` would deliver in the next `dt` seconds.
    pub fn within(&self, dt: f64) -> f64 {
        if self.uses <= 0.0 {
            return 0.0;
        }
        self.uses * (dt / self.left).min(1.0)
    }

    /// How much of the next `dt` seconds they take, when they are seconds themselves.
    pub fn share(&self, dt: f64) -> f64 {
        (self.within(dt) / dt).min(1.0)
    }

    /// The uses delivered in the next `dt` seconds.
    pub fn tick(&mut self, dt: f64) -> f64 {
        if self.uses <= 0.0 {
            return 0.0;
        }
        let part = self.within(dt);
        self.uses -= part;
        self.left = (self.left - dt).max(0.0);
        part
    }
}

impl CastMemory {
    /// Loads `own` uses for the caster's side and `on` for the enemies.
    pub fn burn(&mut self, own: f64, on: [f64; MAX_SIDE], seconds: f64) {
        self.own.add(own, seconds);
        for (burning, hit) in self.foes.iter_mut().zip(on) {
            burning.add(hit, seconds);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Memory {
    pub casts: Vec<CastMemory>,
    /// Stacks of each kind and the seconds since something added to them.
    pub stacks: Vec<(f64, f64)>,
    /// Uses and pending attack of each effect with its own cooldown.
    pub procs: Vec<(Refill, f64)>,
    /// Events counted by each cycle, per enemy (or all in the first).
    pub cycles: Vec<[f64; MAX_SIDE]>,
    /// Stacks each stored effect has put on each enemy.
    pub stored: Vec<[f64; MAX_SIDE]>,
    pub marks: Vec<[f64; MAX_SIDE]>,
    /// Seconds each burn has left on each enemy.
    pub burns: Vec<[f64; MAX_SIDE]>,
    /// The same of what each heal that burns waits for set off.
    pub warming: Vec<[f64; MAX_SIDE]>,
    /// One number per extra: weapons in hand, units standing or seconds of echo.
    pub extras: Vec<f64>,
    /// Chance of each lifeline, stasis and second life being still there to use.
    pub lifelines: Vec<f64>,
    pub stasis: Vec<f64>,
    pub undying: f64,
    pub revives: Vec<f64>,
    /// Hits by what went off once the last step had been counted.
    pub struck: [f64; MAX_SIDE],
    /// Uses on their way to land.
    pub late: Vec<Late>,
    /// Channels on their way to their one blow.
    pub gathering: Vec<Gathering>,
    /// What it got lately of what allies share.
    pub recent: Vec<Recent>,
}

impl Memory {
    /// Ready as far as the time since the last fight allows, and nothing stacked.
    pub fn new(roster: &Roster, unit: &Unit, rhythm: &Rhythm) -> Self {
        let offense = &unit.offense;
        let defense = &unit.defense;
        fn all(rhythm: &Rhythm, recharges: impl Iterator<Item = f64>) -> Vec<f64> {
            recharges.map(|r| rhythm.ready(r, 1.0)).collect()
        }
        Self {
            casts: unit
                .casts
                .iter()
                .map(|cast| (cast, roster.regained(cast.recharge, cast.stored)))
                .map(|(cast, regained)| CastMemory {
                    refill: Refill::new(
                        rhythm.ready(cast.recharge, cast.stored),
                        cast.stored,
                        cast.wind_up * regained,
                    ),
                    each: cast.trigger.as_ref().filter(|trigger| trigger.per_target).map(|_| {
                        let ready = rhythm.ready(cast.recharge, cast.stored);
                        Box::new(Each::new(ready, cast.stored))
                    }),
                    turn: (cast.wait > 0.0).then(|| Box::new(Refill::new(1.0, 1.0, 0.0))),
                    // One ready in half of the fights is used there as in any other, so on average
                    // it comes out at half the pace, not in half the time.
                    pace: rhythm.ready(cast.recharge, 1.0)
                        / match cast.needs {
                            // Held back for a moment that is over by the clock, and used in it.
                            Some(_) => WINDOW / roster.stretch,
                            None => window(regained, roster.stretch),
                        },
                    ..CastMemory::default()
                })
                .collect(),
            stacks: vec![(0.0, 0.0); offense.stacks.len()],
            procs: offense
                .procs
                .iter()
                .map(|proc| (Refill::new(rhythm.ready(proc.recharge, 1.0), 1.0, 0.0), 0.0))
                .collect(),
            cycles: offense
                .cycles
                .iter()
                .map(|c| [c.already; MAX_SIDE])
                .collect(),
            stored: vec![[0.0; MAX_SIDE]; offense.stored.len()],
            marks: vec![[0.0; MAX_SIDE]; offense.marks.len()],
            burns: vec![[0.0; MAX_SIDE]; offense.burns.len()],
            warming: vec![[0.0; MAX_SIDE]; offense.mending.burning.len()],
            extras: vec![0.0; offense.extras.len()],
            lifelines: all(rhythm, defense.lifelines.iter().map(|l| l.recharge)),
            stasis: all(rhythm, defense.stasis.iter().map(|s| s.recharge)),
            undying: rhythm.ready(defense.undying.1, 1.0),
            revives: all(rhythm, defense.revives.iter().map(|r| r.recharge)),
            struck: [0.0; MAX_SIDE],
            late: Vec::new(),
            gathering: Vec::new(),
            recent: Vec::new(),
        }
    }
}

/// Seconds one use comes out over: longer where people come in one by one, short of the next use.
fn window(regained: f64, stretch: f64) -> f64 {
    (WINDOW * stretch).min(1.0 / regained).max(WINDOW)
}
