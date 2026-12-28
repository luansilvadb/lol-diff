//! Everything that changes during a fight.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::haunt::Haunting;
use super::landed::AllLanded;
use super::memory::Memory;
use super::mods::Mods;
use super::rhythm::Rhythm;
use super::roster::Roster;
use super::state::State;
use crate::model::amount::Live;

/// Where the fight starts from, how late each side reacts and how long such fights last.
pub(crate) struct Opening {
    /// Distance between each pair, mine by theirs.
    pub distance: [[f64; MAX_SIDE]; MAX_SIDE],
    pub delay: [f64; 2],
    /// Seconds of contact by which half of the fights like it are over.
    pub half: f64,
    /// How long since the fight before it.
    pub rhythm: Rhythm,
}

pub(crate) struct Board {
    pub state: [State; MAX_UNITS],
    pub memory: Vec<Memory>,
    /// Distance between each pair in the middle of the step, mine by theirs, how much that changes
    /// in half of one, and how far the pair's kiter has backed off.
    pub distance: [[f64; MAX_SIDE]; MAX_SIDE],
    pub drift: [[f64; MAX_SIDE]; MAX_SIDE],
    pub retreated: [[f64; MAX_SIDE]; MAX_SIDE],
    /// Seconds each pair still has out of everybody else's reach.
    pub apart: [[f64; MAX_SIDE]; MAX_SIDE],
    /// How many of each team died during the last step.
    pub fallen: [f64; 2],
    /// Who still acts though it fell: `haunt`.
    pub haunt: Haunting,
    /// Healing each team gave one another during it.
    pub nursed: [f64; 2],
    /// Hits everyone landed during the last step.
    pub landed: AllLanded,
    /// Seconds of the last step, and how many times as long this one is.
    pub last: f64,
    pub longer: f64,
    pub mods: Mods,
}

impl Board {
    pub fn new(roster: &Roster, opening: &Opening) -> Self {
        let mut state = [State::default(); MAX_UNITS];
        for (i, (state, unit)) in state.iter_mut().zip(&roster.units).enumerate() {
            for (_, amount, magic_only) in &unit.defense.barriers {
                let value = amount.typical(&Live::default(), i);
                let power = 1.0 + unit.stats.heal_shield_power;
                if *magic_only {
                    state.magic_barrier += value * power;
                } else {
                    state.barrier += value * power;
                }
            }
            state.health = unit.start_health;
            state.pool = unit.start_health / unit.stats.health;
            state.up = 1.0;
            state.mana = unit.start_mana;
            state.veil.standing = opening.rhythm.ready(unit.defense.spell_shield, 1.0);
        }
        Self {
            state,
            memory: roster
                .units
                .iter()
                .map(|unit| Memory::new(roster, unit, &opening.rhythm))
                .collect(),
            distance: opening.distance,
            drift: [[0.0; MAX_SIDE]; MAX_SIDE],
            retreated: [[0.0; MAX_SIDE]; MAX_SIDE],
            apart: [[0.0; MAX_SIDE]; MAX_SIDE],
            fallen: [0.0; 2],
            haunt: Haunting::default(),
            nursed: [0.0; 2],
            landed: Default::default(),
            last: f64::INFINITY,
            longer: 0.0,
            mods: Mods::new(roster.units.len(), roster.mods.len()),
        }
    }
}
