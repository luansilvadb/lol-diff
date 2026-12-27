//! One reusable piece of behaviour: a passive, an active, or part of one.

use serde::{Deserialize, Serialize};

use super::{Condition, Effect, On, Trigger};
use crate::kit::{Charges, Formula};

/// Pieces of one sheet with the same name are parts of one effect and share its stacks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    /// The game's name of the passive or active; the item's or rune's own where it gives none.
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub active: bool,
    pub trigger: Trigger,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    pub on: On,
    /// Nothing of it happens to an owner who fights alone: an ally guarded, near or behind is what
    /// it takes. Without this, the owner's part of `on` needs nobody.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub with_ally: bool,
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown: Option<Formula>,
    /// The cooldown runs apart for each unit hit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_target: bool,
    /// The same cast sets it off again on the same unit only after this many seconds. It limits
    /// abilities that hit many times; a new cast is not held back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_cast: Option<f64>,
    /// Taking damage from a champion starts the cooldown over.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restarts_on_damage: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<Charges>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// The radius grows from `radius` to this when damage creates the area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_radius: Option<f64>,
    /// How many units it can touch at once, where limited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Formula>,
    /// What a unit gets of it that already has it from another owner. Without one, copies held by
    /// different owners add up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<Shared>,
    /// The same piece with a ranged owner's figures, where they differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranged: Option<Box<Piece>>,
}

/// How the same piece of a second owner counts on a unit the first one's is on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    /// For this long after the first; `None` is for as long as the first one holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    /// What is left of the next one: 0 when the two do not add up at all.
    pub share: f64,
}

impl Piece {
    pub fn for_owner(&self, ranged: bool) -> &Piece {
        match &self.ranged {
            Some(other) if ranged => other,
            _ => self,
        }
    }
}
