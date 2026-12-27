//! What is known about one player at this minute: me, an ally or an enemy.

use crate::catalog::Catalog;
use crate::lane::Lane;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Owned {
    pub id: u32,
    /// Minute it was first seen in the inventory; growth is counted from here.
    pub since: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots {
    /// Inventory places, the trinket left out.
    pub total: usize,
    /// The lane's quest keeps the boots in a place of their own.
    pub boots_apart: bool,
}

impl Default for Slots {
    fn default() -> Self {
        Slots {
            total: 6,
            boots_apart: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub lane: Lane,
    pub ranged: bool,
    pub minute: f64,
    /// Gold not spent yet.
    pub gold: f64,
    /// Gold earned in the whole match, spent or not.
    pub earned: f64,
    pub owned: Vec<Owned>,
    pub slots: Slots,
    /// The minute the basic boots come for nothing, to whoever has the rune that brings them: until
    /// then the game sells them none. None for everyone else, and once the pair is there.
    pub free_boots: Option<f64>,
}

impl Player {
    /// The minute boots come by themselves, while they are still on their way.
    pub(crate) fn awaits_boots(&self, catalog: &Catalog) -> Option<f64> {
        let shod = self.owned.iter().any(|owned| catalog.is_boots(owned.id));
        self.free_boots.filter(|at| at.is_finite() && !shod)
    }
}
