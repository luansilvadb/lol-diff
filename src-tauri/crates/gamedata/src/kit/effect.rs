//! What an ability does when it lands: damage and healing, control, movement, bonuses, states.

use serde::{Deserialize, Serialize};

use super::Formula;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitKind {
    Physical,
    Magic,
    True,
    Heal,
    Shield,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Timing {
    #[default]
    Instant,
    NextAttack,
    PerAttack,
    PerStack,
    /// The whole amount, dealt over that long.
    Over(Formula),
    /// The amount each `interval` seconds, for `seconds` when known.
    Every {
        interval: f64,
        seconds: Option<Formula>,
    },
}

/// Which of an ability's numbers count. A fight in normal use adds up `Always` only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    #[default]
    Always,
    /// Only if something else happens (a wall, a mark, low health).
    IfCondition,
    /// The same hit at its best; replaces `Always`, never adds to it.
    AtBest,
    /// Other hits of this ability already summed up.
    Total,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    pub kind: HitKind,
    pub formula: Formula,
    pub timing: Timing,
    pub when: When,
    /// How many times it lands on one target.
    pub count: f64,
    pub on_hit: bool,
    /// Scales with critical strikes: through the critical terms of the formula when it has any,
    /// by the attack's critical multiplier otherwise.
    pub crit: bool,
    /// A shield that only takes magic damage.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub magic_only: bool,
    /// The whole damage of the empowered attack, in place of the plain one, not on top of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaces_attack: bool,
    /// The game's name of the value it was read from.
    pub source: String,
}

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
/// Amounts are fractions for attack speed, move speed and damage reduction; flat for the rest.
pub enum BoostStat {
    AttackSpeed,
    MoveSpeed,
    FlatMoveSpeed,
    Armor,
    MagicResist,
    DamageReduction,
    AttackDamage,
    AbilityPower,
    AttackRange,
    Health,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boost {
    pub stat: BoostStat,
    pub amount: Formula,
    pub duration: Option<Formula>,
    pub ally: bool,
    /// Another figure for a stat the ability already raises (the empowered or raised one): a
    /// plain fight counts the first only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub conditional: bool,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub kind: StateKind,
    pub seconds: Option<Formula>,
}
