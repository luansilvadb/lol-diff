//! A champion's combat sheet: what each ability does in numbers, read from the game's own files
//! by `gamedata-kits`, so a fight can be run without reading any text. Fractions are 0..1, bonus
//! attack speed included (0.5 is 50%). Per-rank lists start at rank 1; one value holds for all.

mod ability;
mod casting;
mod control;
mod depends;
mod effect;
mod formula;
mod health_cost;
mod mechanic;
mod recharge;
mod upkeep;
mod whom;

pub use crate::gear::{Refund, Refunded, Shred};
pub use ability::{Ability, Empowered, Resource, Slot, Target, Unresolved};
pub use casting::{Channel, Charge};
pub use control::{Control, ControlKind, Dash, State, StateKind};
pub use depends::{Circumstance, Depends, SHRED};
pub use effect::{Boost, BoostStat, Hit, HitKind, Timing, When};
pub use formula::{Factor, Formula, Scope, Stat, StatRef, Term};
pub use health_cost::{HealthCost, Spared};
pub use mechanic::{Leaning, Mechanic, Trigger};
pub use recharge::{Charges, CooldownByAttackSpeed, CooldownRefund};
pub use upkeep::Upkeep;
pub use whom::{Help, Leap, LeapTo, Whom};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kit {
    /// The game's alias, in lower case: "monkeyking".
    pub champion: String,
    pub attack: Attack,
    pub abilities: Vec<Ability>,
    /// What the abilities' numbers alone cannot say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mechanics: Vec<Mechanic>,
    /// Why the automatic reading looks too thin for this champion without a complement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Attack {
    pub range: f64,
    pub ranged: bool,
    /// Fraction of the attack's duration spent before it lands.
    pub windup: f64,
    pub base_attack_speed: f64,
    /// Bonus attack speed multiplies this, not the base.
    pub attack_speed_ratio: f64,
    /// Bonus attack speed gained per level, as a fraction.
    pub attack_speed_per_level: f64,
    /// Where bonus attack speed counts for nothing, the fraction the base itself gains per level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_growth_per_level: Option<f64>,
    pub missile_speed: Option<f64>,
    /// The champion level from which a melee champion's attacks are ranged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranged_from_level: Option<u8>,
}
