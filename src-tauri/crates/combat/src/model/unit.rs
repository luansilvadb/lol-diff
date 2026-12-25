use super::cast::Cast;
use super::defense::Defense;
use super::modifier::Mod;
use super::offense::Offense;
use crate::input::Stats;

/// A fighter as the simulation reads it. Built once, so that no step allocates.
#[derive(Clone, Debug)]
pub(crate) struct Unit {
    /// Sanitized attributes, allies' auras included.
    pub stats: Stats,
    pub start_health: f64,
    pub start_mana: f64,
    /// Distance the fighter tries to hold from whom it hits.
    pub stance: f64,
    /// Farthest it can hurt from, with attacks or abilities.
    pub reach: f64,
    /// 1 for who fights in the front line, 0 for who stands behind it.
    pub front: f64,
    /// Rough damage per second by type if left to work.
    pub threat: [f64; 3],
    /// Extra share of damage granted by allies.
    pub damage_share: f64,
    pub casts: Vec<Cast>,
    /// How many of them move it when it wants to.
    pub leaps: usize,
    pub offense: Offense,
    pub defense: Defense,
}

pub(crate) struct Built {
    pub units: Vec<Unit>,
    pub mods: Vec<Mod>,
}
