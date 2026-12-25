//! What one use gives to (or takes from) one unit, damage to enemies aside.

use super::amount::Amount;
use super::payload::{Granted, Hit};
use crate::input::Shared;

#[derive(Clone, Debug, Default)]
pub(crate) struct Parcel {
    /// Damage aimed at the caster's own side: a price paid in health, never the last point of it.
    pub costs: Vec<Hit>,
    pub heal: Option<Amount>,
    /// Amount, seconds and whether it only takes magic damage.
    pub shields: Vec<(Amount, f64, bool)>,
    pub mods: Vec<u16>,
    pub states: Vec<Granted>,
    /// Lifts controls; true lifts knock-ups too.
    pub cleanse: Option<bool>,
    /// Seconds of cut healing.
    pub wound: f64,
    pub mana: Option<Amount>,
    /// Abilities, whether the amount is a share of what is left, and the amount.
    pub refunds: Vec<(u16, bool, Amount)>,
    pub retreat: Option<Amount>,
    pub clear_deferred: bool,
    /// Whom its heal and shields are shared with, and how many times one use puts it.
    pub shared: Option<(Shared, f64)>,
}

impl Parcel {
    pub fn is_empty(&self) -> bool {
        let gives = self.heal.is_none() && self.shields.is_empty() && self.mods.is_empty();
        let touches = self.costs.is_empty() && self.states.is_empty() && self.cleanse.is_none();
        let rest = self.wound <= 0.0 && self.mana.is_none() && self.refunds.is_empty();
        gives && touches && rest && self.retreat.is_none() && !self.clear_deferred
    }

    /// Whether all it does is lift controls.
    pub fn only_cleanses(&self) -> bool {
        self.cleanse.is_some() && self.heal.is_none() && self.shields.is_empty()
    }
}
