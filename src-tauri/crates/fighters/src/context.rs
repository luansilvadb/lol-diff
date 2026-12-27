//! What every translation reads: who is fighting and, once the items are known, the final stats.

use std::cell::{Cell, RefCell};

use combat::Stats;

use crate::left_out::LeftOut;
pub(crate) use crate::who::{Casts, Who};

/// What is known once the items are.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Final {
    pub stats: Stats,
    /// Adaptive damage is physical.
    pub physical: bool,
    pub item_haste: f64,
    pub summoner_haste: f64,
    /// Haste only the basic abilities, or only the ultimate, have.
    pub basic_haste: f64,
    pub ultimate_haste: f64,
    /// Share of the base mana regeneration added.
    pub mana_regen: f64,
    /// Energy each attack adds towards an Energized one, on top of the usual.
    pub energy: f64,
}

pub(crate) struct Ctx<'c> {
    pub who: &'c Who,
    known: Option<&'c Final>,
    asked: Cell<bool>,
    /// Units of growth of the item being translated.
    units: Cell<Option<f64>>,
    /// Whether what is being translated is an item, which has units.
    counts_units: Cell<bool>,
    /// Where what is not translated is written down; nothing is on the hot path.
    notes: Option<RefCell<Vec<LeftOut>>>,
}

impl<'c> Ctx<'c> {
    /// Before the items are known.
    pub fn early(who: &'c Who) -> Self {
        Self {
            who,
            known: None,
            asked: Cell::new(false),
            units: Cell::new(None),
            counts_units: Cell::new(false),
            notes: Some(RefCell::default()),
        }
    }

    pub fn with(who: &'c Who, known: &'c Final) -> Self {
        Self {
            who,
            known: Some(known),
            asked: Cell::new(false),
            units: Cell::new(None),
            counts_units: Cell::new(false),
            notes: None,
        }
    }

    /// The final stats; asking for them too early marks the translation as one to run again, and
    /// answers with an ordinary fighter's so that it can go on.
    pub fn known(&self) -> Final {
        match self.known {
            Some(known) => *known,
            None => {
                self.ask();
                Final { stats: ordinary(), physical: self.who.adaptive_physical, ..Final::default() }
            }
        }
    }

    pub fn stats(&self) -> Stats {
        self.known().stats
    }

    /// Stacks brought into the fight. Those a key farms depend on the haste of the items.
    pub fn count(&self, name: &str) -> Option<f64> {
        let Some(farmed) = self.who.farmed.as_ref().filter(|farmed| farmed.name == name) else {
            return self.who.count(name);
        };
        match self.known {
            Some(known) => Some(farmed.count(known)),
            None => {
                self.ask();
                self.who.count(name)
            }
        }
    }

    /// Units of growth the item being translated has: like the stats, known only with the items.
    pub fn units(&self) -> f64 {
        self.units.get().unwrap_or_else(|| {
            self.ask();
            0.0
        })
    }

    pub fn set_units(&self, units: f64) {
        self.units.set(Some(units));
        self.counts_units.set(true);
    }

    pub fn counts_units(&self) -> bool {
        self.counts_units.get()
    }

    /// From here on what is translated is an item.
    pub fn of_an_item(self) -> Self {
        self.counts_units.set(true);
        self
    }

    pub fn ask(&self) {
        self.asked.set(true);
    }

    pub fn take_asked(&self) -> bool {
        self.asked.replace(false)
    }

    pub fn note(&self, make: impl FnOnce() -> LeftOut) {
        if let Some(notes) = &self.notes {
            let left = make();
            let mut notes = notes.borrow_mut();
            if !notes.contains(&left) {
                notes.push(left);
            }
        }
    }

    pub fn take_notes(&self) -> Vec<LeftOut> {
        self.notes.as_ref().map(RefCell::take).unwrap_or_default()
    }
}

/// A fighter halfway through a match, for sizes worked out before the items are known.
pub(crate) fn ordinary() -> Stats {
    Stats {
        health: 2200.0,
        base_health: 1600.0,
        armor: 80.0,
        base_armor: 60.0,
        magic_resist: 50.0,
        base_magic_resist: 40.0,
        base_attack_damage: 85.0,
        bonus_attack_damage: 60.0,
        ability_power: 100.0,
        attack_speed: 1.0,
        mana: 1000.0,
        base_mana: 800.0,
        base_move_speed: 340.0,
        move_speed: 380.0,
        bonus_attack_speed: 0.4,
        ..Stats::default()
    }
}
