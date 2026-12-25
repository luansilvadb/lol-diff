//! What a fighter's abilities and effects remember from step to step.

use super::constants::MAX_SIDE;
use super::roster::Roster;
use crate::model::unit::Unit;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CastMemory {
    pub charge: f64,
    /// Share of one use's damage over time still to land, and the seconds it has left.
    pub burning: f64,
    pub burn_left: f64,
    /// Empowered basic attacks waiting.
    pub empowered: f64,
    /// Seconds of channel still running.
    pub channel: f64,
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
        }
    }
}
