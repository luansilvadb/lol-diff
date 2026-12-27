//! Who is fighting, and which of the simulator's abilities are what.

use gamedata::kit::{Hit, Slot};

use crate::farmed::Farmed;

/// Who is fighting, with everything the items cannot change already decided.
#[derive(Clone, Debug, Default)]
pub(crate) struct Who {
    pub level: u8,
    pub minute: f64,
    pub ranged: bool,
    pub uses_mana: bool,
    pub uses_energy: bool,
    pub alone: bool,
    /// Which way adaptive force goes when nothing decides it.
    pub adaptive_physical: bool,
    /// Ranks of the passive (always 1), Q, W, E and R.
    pub ranks: [u8; 5],
    /// The hit of the ultimate that sizes the ground an item burns where it lands.
    pub ultimate_hit: Option<Hit>,
    /// Stacks brought into the fight, by the name formulas give them.
    pub counts: Vec<(String, f64)>,
    /// The one of `counts` that a key farms, for each haste: there it is as an ordinary player has it.
    pub farmed: Option<Farmed>,
    /// Haste of what items do, which only runes give.
    pub item_haste: f64,
    pub casts: Casts,
}

/// Which positions of `Fighter::abilities` are what, as masks.
#[derive(Clone, Debug, Default)]
pub(crate) struct Casts {
    /// By slot: P, Q, W, E, R.
    pub slots: [u16; 5],
    /// The abilities that damage, and those that do it with magic or true damage.
    pub damaging: u16,
    pub magic: u16,
    pub physical: u16,
    /// Those that move the champion, and those that immobilize.
    pub dashing: u16,
    pub immobilizing: u16,
    /// Abilities that land in a second of fighting, and uses of each slot in one.
    pub hits_per_second: f64,
    pub paces: [f64; 5],
    /// Seconds the ultimate takes to come back.
    pub ultimate_cooldown: f64,
    /// Summoner spells, each with its cooldown.
    pub spells: Vec<(u16, f64)>,
    /// Shares of its damage that are magic or true, and that come from attacks.
    pub magic_share: f64,
    pub attack_share: f64,
    /// Damage dealt in a second of fighting, before resistances.
    pub damage_per_second: f64,
    /// Mean mana of a cast, and the mana spent in a second of fighting, each key at its own pace.
    pub mana_cost: f64,
    pub mana_per_second: f64,
}

impl Who {
    pub fn rank(&self, slot: Slot) -> u8 {
        self.ranks[slot as usize]
    }

    pub fn count(&self, name: &str) -> Option<f64> {
        self.counts.iter().find(|(known, _)| known == name).map(|(_, count)| *count)
    }
}

impl Casts {
    pub fn of(&self, slot: Slot) -> u16 {
        self.slots[slot as usize]
    }

    pub fn own(&self) -> u16 {
        self.slots.iter().fold(0, |all, mask| all | mask)
    }

    pub fn basic(&self) -> u16 {
        self.own() & !self.of(Slot::R)
    }

    /// The position of the first ability of a slot.
    pub fn index(&self, slot: Slot) -> Option<u8> {
        let mask = self.of(slot);
        (mask != 0).then(|| mask.trailing_zeros() as u8)
    }
}
