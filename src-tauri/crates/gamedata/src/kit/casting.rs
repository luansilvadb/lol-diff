//! What the champion does while an ability is being cast.

use serde::{Deserialize, Serialize};

/// Held and let go: beyond the cast time, the `AtBest` hits replace the ordinary ones bit by bit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    /// Until it is at its most.
    pub seconds: f64,
    /// The champion walks and aims meanwhile.
    pub walks: bool,
    /// How far it reaches held all the way, where that grows, and how far it dashes if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    /// Held all the way, what it sets off on its target hits that much harder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amplifies: Option<f64>,
}

/// What the champion keeps doing for as long as the cast takes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub walks: bool,
    /// A stun, a silence or being thrown puts an end to it.
    pub breaks: bool,
    /// Seconds it goes on for past the cast time, what it does having begun already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<f64>,
    /// What it deals comes in one blow once it is over, or as soon as it is broken, in the share of
    /// it that had gone by.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_end: bool,
}
