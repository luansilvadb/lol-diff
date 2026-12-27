//! What an ability does besides numbers on a health bar: control, movement and states.

use serde::{Deserialize, Serialize};

use super::Formula;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlKind {
    Stun,
    Root,
    KnockUp,
    KnockBack,
    Pull,
    Slow,
    Silence,
    Suppress,
    Charm,
    Fear,
    Taunt,
    Sleep,
    Drowsy,
    Ground,
    Blind,
    Polymorph,
    Disarm,
    Berserk,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Control {
    pub kind: ControlKind,
    /// Seconds; empty when the game gives none (a displacement's own flight).
    pub duration: Formula,
    /// Where it grows with distance or charge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longest: Option<Formula>,
    /// How much a slow takes, 0..1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strength: Option<Formula>,
    pub conditional: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dash {
    pub distance: Option<f64>,
    /// Instant: cannot be caught in the air.
    pub blink: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StateKind {
    Untargetable,
    Invulnerable,
    Invisible,
    CcImmune,
    SpellShield,
    Stasis,
    /// Cannot die while it lasts.
    Undying,
    AttackReset,
    /// Enemy attacks miss.
    Dodge,
    /// Attacks or projectiles coming from the front are stopped.
    Block,
    SlowImmune,
    /// Only enemies no farther than `within` can aim at the champion or hurt it.
    Shrouded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub kind: StateKind,
    pub seconds: Option<Formula>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<f64>,
}
