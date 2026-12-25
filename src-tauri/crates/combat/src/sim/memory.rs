//! What a fighter's abilities and effects remember from step to step.

use super::constants::MAX_SIDE;
use super::roster::Roster;
use super::shared::Recent;
use crate::model::unit::Unit;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CastMemory {
    pub charge: f64,
    /// What is still to be delivered over time on each enemy, and on the caster's side.
    pub foes: [Burning; MAX_SIDE],
    pub own: Burning,
    /// Empowered basic attacks waiting.
    pub empowered: f64,
    /// Seconds every attack still carries the payload.
    pub lasting: f64,
    /// Seconds of channel still running.
    pub channel: f64,
    /// Energy or damage a trigger has built up, or whether one of a single time has gone off.
    pub gauge: f64,
    /// Seconds of walking a skill shot is taking from each enemy, and those landed this step.
    pub hold: [f64; MAX_SIDE],
    pub holding: [f64; MAX_SIDE],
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

    /// The uses delivered in the next `dt` seconds.
    pub fn tick(&mut self, dt: f64) -> f64 {
        if self.uses <= 0.0 {
            return 0.0;
        }
        let part = self.uses * (dt / self.left).min(1.0);
        self.uses -= part;
        self.left = (self.left - dt).max(0.0);
        part
    }
}

impl CastMemory {
    /// Loads `own` uses for the caster's side and, less the `ticked` share, `on` for the enemies.
    pub fn burn(&mut self, own: f64, on: [f64; MAX_SIDE], ticked: f64, seconds: f64) {
        self.own.add(own, seconds);
        for (burning, hit) in self.foes.iter_mut().zip(on) {
            burning.add(hit * (1.0 - ticked), seconds);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Memory {
    pub casts: Vec<CastMemory>,
    pub stacks: Vec<f64>,
    /// Charge and pending attack of each effect with its own cooldown.
    pub procs: Vec<(f64, f64)>,
    /// Events counted by each cycle, per enemy (or all in the first).
    pub cycles: Vec<[f64; MAX_SIDE]>,
    /// Stacks each stored effect has put on each enemy.
    pub stored: Vec<[f64; MAX_SIDE]>,
    pub marks: Vec<[f64; MAX_SIDE]>,
    /// Seconds each burn has left on each enemy.
    pub burns: Vec<[f64; MAX_SIDE]>,
    /// One number per extra: weapons in hand, units standing or seconds of echo.
    pub extras: Vec<f64>,
    /// Share of each lifeline and stasis still unused (1 before it happens).
    pub lifelines: Vec<f64>,
    pub stasis: Vec<f64>,
    pub undying: f64,
    pub revive: f64,
    /// Seconds left and size of each of the fight's modifiers on this fighter.
    pub mods: Vec<(f64, f64)>,
    /// What it got lately of what allies share.
    pub recent: Vec<Recent>,
}

impl Memory {
    /// Everything ready, nothing stacked.
    pub fn new(roster: &Roster, unit: &Unit) -> Self {
        let offense = &unit.offense;
        let defense = &unit.defense;
        Self {
            casts: unit
                .casts
                .iter()
                .map(|cast| CastMemory {
                    charge: cast.stored,
                    ..CastMemory::default()
                })
                .collect(),
            stacks: vec![0.0; offense.stacks.len()],
            procs: vec![(1.0, 0.0); offense.procs.len()],
            cycles: vec![[0.0; MAX_SIDE]; offense.cycles.len()],
            stored: vec![[0.0; MAX_SIDE]; offense.stored.len()],
            marks: vec![[0.0; MAX_SIDE]; offense.marks.len()],
            burns: vec![[0.0; MAX_SIDE]; offense.burns.len()],
            extras: vec![0.0; offense.extras.len()],
            lifelines: vec![1.0; defense.lifelines.len()],
            stasis: vec![1.0; defense.stasis.len()],
            undying: f64::from(defense.undying > 0.0),
            revive: f64::from(defense.revive.is_some()),
            mods: vec![(0.0, 0.0); roster.mods.len()],
            recent: Vec::new(),
        }
    }
}
