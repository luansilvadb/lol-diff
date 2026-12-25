//! Whom an ability is for: who gets what it gives, and where it takes the champion.

use serde::{Deserialize, Serialize};

use super::Trigger;

/// Who gets a heal, a shield, a bonus or a state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Whom {
    /// The champion alone.
    #[default]
    Caster,
    /// One ally who is not the champion: worth nothing to one who fights alone.
    OtherAlly,
    /// Every ally near but not the champion, who gets something else or nothing.
    OtherAllies,
    /// One ally or the champion, whichever is chosen.
    AllyOrSelf,
    /// The champion and one ally with it.
    Both,
    /// Every ally near, the champion included.
    Team,
}

/// One heal, shield, bonus or state of an ability that is not for the champion alone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Help {
    /// `Hit::source` of the heal or shield, or the name of the state or of the stat.
    pub what: String,
    pub whom: Whom,
    /// How far around the champion it gets, where the rest of the ability goes farther.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<f64>,
}

/// The champion's own movement.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leap {
    pub distance: Option<f64>,
    /// Instant: cannot be caught in the air.
    pub blink: bool,
    #[serde(default, skip_serializing_if = "LeapTo::is_free")]
    pub to: LeapTo,
    /// What sets it off, where no key does: each attack, each cast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<Trigger>,
    /// How far it goes without boots, where they lengthen it: `distance` is with the best ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub barefoot: Option<f64>,
}

/// What a leap is good for: a way in is no way out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeapTo {
    /// Wherever it is pointed: in or out.
    #[default]
    Free,
    /// Only onto or through the enemy it is used on.
    Enemy,
    /// Only to an ally.
    Ally,
    /// Only away: the recoil of a shot, or back to where the champion was.
    Away,
}

impl LeapTo {
    fn is_free(&self) -> bool {
        *self == Self::Free
    }
}
