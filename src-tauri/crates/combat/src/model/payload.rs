//! What one use of an ability or of a triggered effect puts on the fight, sorted by when it lands
//! and on whom. Every packet ends up in exactly one place here, so none is ever dropped.

use super::amount::Amount;
use super::parcel::Parcel;
use crate::input::{ControlKind, StateKind};

/// One typed amount of damage.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub kind: usize,
    pub amount: Amount,
    /// How many times `amount` a cut on critical strikes would take off it, were the cut whole.
    pub crit: f64,
}

/// `Hit::crit` of an average that has the critical strikes in it. `even` is `Stats::even_crits`.
pub(crate) fn critical_share(chance: f64, multiplier: f64, even: bool) -> f64 {
    let multiplier = if even { 1.0 } else { multiplier };
    chance * multiplier / (1.0 - chance + chance * multiplier)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Payload {
    pub now: Bundle,
    /// Spread evenly over `over_seconds`.
    pub over: Bundle,
    pub over_seconds: f64,
    /// Rides the next `attacks` basic attacks.
    pub next: Bundle,
    pub attacks: f64,
    /// Rides every basic attack for `lasting_seconds`.
    pub lasting: Bundle,
    pub lasting_seconds: f64,
    pub controls: Vec<(ControlKind, f64)>,
    pub slows: Vec<(f64, f64)>,
    /// `harms` and `blockable`, once it is `sum_up`.
    pub lands: bool,
    pub stopped: bool,
}

impl Payload {
    pub fn bundles(&self) -> [&Bundle; 4] {
        [&self.now, &self.over, &self.next, &self.lasting]
    }

    pub fn bundles_mut(&mut self) -> [&mut Bundle; 4] {
        [
            &mut self.now,
            &mut self.over,
            &mut self.next,
            &mut self.lasting,
        ]
    }

    /// Writes down what there is in it once nothing more goes in. Every use asks, and looking into
    /// each list again took a twentieth of a large fight.
    pub fn sum_up(&mut self) {
        (self.lands, self.stopped) = (self.harms(), self.blockable());
        for bundle in self.bundles_mut() {
            let wide = bundle.wide.iter_mut().map(|wide| &mut wide.parcel);
            let near = [&mut bundle.foe, &mut bundle.own, &mut bundle.ally];
            for parcel in near.into_iter().chain(wide) {
                parcel.take_if(|parcel| parcel.is_empty());
            }
            let (gifts, anything) = (bundle.parcels().next().is_some(), !bundle.is_empty());
            bundle.has = Has { gifts, anything };
        }
    }

    /// Whether anything of it lands on an enemy.
    pub fn harms(&self) -> bool {
        !self.controls.is_empty()
            || !self.slows.is_empty()
            || self.bundles().iter().any(|b| b.harms())
    }

    /// Whether anything of it makes the next hits on someone do less.
    pub fn guards(&self) -> bool {
        let mut all = self.bundles().into_iter().flat_map(Bundle::parcels);
        all.any(|parcel| !parcel.guards.is_empty())
    }

    /// Whether spell shields have something to stop: what arrives with the cast itself.
    pub fn blockable(&self) -> bool {
        !self.controls.is_empty() || !self.slows.is_empty() || self.now.harms() || self.over.harms()
    }

    /// The parcels for the caster's side, in every bundle.
    pub fn friendly(&self) -> impl Iterator<Item = &Parcel> {
        let both = self.bundles().into_iter().flat_map(|b| [&b.own, &b.ally]);
        both.filter_map(|parcel| parcel.as_deref())
    }
}

/// Which enemies something lands on, apart from whom the use is aimed at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reach {
    /// Every enemy this close to the caster.
    Around(f64),
    /// This many enemies beside the one hit.
    Splash(f64),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Bundle {
    /// Damage on the enemies hit.
    pub damage: Vec<Hit>,
    /// Everything else put on the enemies hit.
    pub foe: Kept,
    /// What lands around the caster or beside the target.
    pub wide: Vec<Wide>,
    pub own: Kept,
    pub ally: Kept,
    pub has: Has,
}

/// Room for a parcel is only made for something to go in: an ability has a dozen places for one, and
/// most of them stay empty.
pub(crate) type Kept = Option<Box<Parcel>>;

/// What a bundle has in it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Has {
    /// Anything but damage.
    pub gifts: bool,
    pub anything: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Wide {
    pub reach: Reach,
    pub damage: Vec<Hit>,
    pub parcel: Kept,
}

impl Bundle {
    pub fn harms(&self) -> bool {
        let foe = self.foe.as_ref();
        !self.damage.is_empty() || !self.wide.is_empty() || foe.is_some_and(|p| !p.is_empty())
    }

    pub fn is_empty(&self) -> bool {
        !self.harms() && self.parcels().next().is_none()
    }

    /// Those with something in them.
    fn parcels(&self) -> impl Iterator<Item = &Parcel> {
        let near = [&self.foe, &self.own, &self.ally].into_iter();
        near.chain(self.wide.iter().map(|wide| &wide.parcel))
            .filter_map(|parcel| parcel.as_deref())
            .filter(|parcel| !parcel.is_empty())
    }

    /// The group that lands with `reach`.
    pub fn at(&mut self, reach: Reach) -> &mut Wide {
        let found = self.wide.iter().position(|w| w.reach == reach);
        let index = found.unwrap_or_else(|| {
            self.wide.push(Wide {
                reach,
                damage: Vec::new(),
                parcel: None,
            });
            self.wide.len() - 1
        });
        &mut self.wide[index]
    }
}

/// The state a parcel grants, and for how long.
pub(crate) type Granted = (StateKind, f64);
