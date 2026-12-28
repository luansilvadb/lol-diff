//! What one use gives to (or takes from) one unit, damage to enemies aside.

use super::amount::Amount;
use super::payload::{Granted, Hit};
use crate::input::Shared;

/// The next `hits` on whom it is put on do `less` each, up to a share of the hit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Guard {
    pub hits: f64,
    pub seconds: f64,
    pub less: Amount,
    pub at_most: f64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Parcel {
    /// Damage aimed at the caster's own side: a price paid in health, never the last point of it.
    pub costs: Vec<Hit>,
    /// Apart, as the other two: an amount is large and most parcels have none, and every ability
    /// holds a dozen parcels that each step goes through.
    pub heal: Option<Box<Amount>>,
    /// Amount, seconds and whether it only takes magic damage.
    pub shields: Vec<(Amount, f64, bool)>,
    pub mods: Vec<u16>,
    pub states: Vec<Granted>,
    /// Lifts controls; true lifts knock-ups too.
    pub cleanse: Option<bool>,
    /// Seconds of cut healing.
    pub wound: f64,
    pub mana: Option<Box<Amount>>,
    /// Abilities, whether the amount is a share of what is left, and the amount.
    pub refunds: Vec<(u16, bool, Amount)>,
    pub retreat: Option<Box<Amount>>,
    pub clear_deferred: bool,
    pub guards: Vec<Guard>,
    /// Units it is moved towards the giver's team and away from it, and seconds out of everybody
    /// else's reach with the giver.
    pub pull: Option<Box<Amount>>,
    pub push: Option<Box<Amount>>,
    pub isolates: f64,
    /// Share of the shields destroyed.
    pub shatters: f64,
    /// Whom its heal and shields are shared with, and how many times one use puts it.
    pub shared: Option<(Shared, f64)>,
}

impl Parcel {
    pub fn is_empty(&self) -> bool {
        self.costs.is_empty() && !self.gives()
    }

    /// Whether it does anything besides taking its price.
    pub fn gives(&self) -> bool {
        let nothing = self.heal.is_none() && self.shields.is_empty() && self.mods.is_empty();
        let touches = self.states.is_empty() && self.cleanse.is_none();
        let rest = self.wound <= 0.0 && self.mana.is_none() && self.refunds.is_empty();
        let guards = !self.guards.is_empty() || self.clear_deferred;
        let thrown = self.pull.is_some() || self.push.is_some();
        let moves = self.retreat.is_some() || thrown || self.isolates > 0.0;
        !(nothing && touches && rest) || moves || guards || self.shatters > 0.0
    }

    /// Whether all it does is lift controls.
    pub fn only_cleanses(&self) -> bool {
        self.cleanse.is_some() && self.heal.is_none() && self.shields.is_empty()
    }
}
