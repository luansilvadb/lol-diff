//! What builds up over the match, and what matters outside fights.

use serde::{Deserialize, Serialize};

use super::Effect;
use crate::kit::{Charges, Formula};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Growth {
    pub name: String,
    /// What each unit gives.
    pub per_unit: Vec<Effect>,
    pub max: Option<f64>,
    pub sources: Vec<Source>,
    /// Where units only come from charges: how many are held and the seconds to get one back.
    pub charges: Option<Charges>,
    pub per_target_cooldown: Option<f64>,
    /// The same cast counts again only after this many seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_cast: Option<f64>,
    /// Shortest time from empty to full, used perfectly; None where it depends on the match.
    pub seconds_to_max: Option<f64>,
    /// Gained once full.
    pub at_max: Vec<Effect>,
    /// The item this one turns into once full.
    pub becomes: Option<u32>,
    pub lost_on_death: Option<f64>,
    /// The same growth with a ranged owner's figures, where they differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranged: Option<Box<Growth>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub event: GrowthEvent,
    pub units: f64,
}

/// What makes a growth count. One thing that happens counts once, under the narrowest event the
/// growth lists: a champion hit is a `ChampionHit` and not also an `AbilityHit` or an `Attack`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrowthEvent {
    Attack,
    AbilityHit,
    ChampionHit,
    Takedown,
    Kill,
    Assist,
    MinionKill,
    MonsterKill,
    LargeMonsterKill,
    EpicMonsterKill,
    MinionDeathNearby,
    Second,
    Minute,
    /// Gold earned through the item itself.
    Gold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UtilityKind {
    OutOfCombatSpeed,
    Vision,
    Gold,
    Experience,
    Mobility,
    LaneSustain,
    Waveclear,
    /// Towers and objectives.
    Structures,
    Jungle,
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Utility {
    pub kind: UtilityKind,
    pub name: String,
    pub amount: Option<Formula>,
    /// A ranged owner's figure, where it differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranged: Option<Formula>,
}
