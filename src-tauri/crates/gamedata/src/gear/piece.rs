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
    pub effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown: Option<Formula>,
    /// The cooldown runs apart for each unit hit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub per_target: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<Charges>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// How many units it can touch at once, where limited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Formula>,
    /// The same piece with a ranged owner's figures, where they differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranged: Option<Box<Piece>>,
}

impl Piece {
    pub fn for_owner(&self, ranged: bool) -> &Piece {
        match &self.ranged {
            Some(other) if ranged => other,
            _ => self,
        }
    }
}
