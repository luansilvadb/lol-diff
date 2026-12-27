//! What an ability does when it lands: damage and healing, control, movement, bonuses, states.

use serde::{Deserialize, Serialize};

use super::{Formula, Slot};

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
    /// Only with an ally fighting beside the champion, as in nearly every fight but a duel.
    WithAlly,
    /// Once more for each enemy the key hits past the first: none in a duel.
    PerExtra,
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
    /// The share of the target's health below which it takes the place of the ordinary hit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<f64>,
    /// How long a shield stands, when the game tells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<Formula>,
    /// The whole damage of the empowered attack, in place of the plain one, not on top of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replaces_attack: bool,
    /// Goes off as the attack is made and not by it landing: what applies on-hit effects once more
    /// does not repeat it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_attack: bool,
    /// The game's name of the value it was read from.
    pub source: String,
    /// The key whose rank picks its figures, when it is not the one it is written on: what a
    /// tooltip says of another key, or what a mechanic took from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranks_of: Option<Slot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
/// Amounts are fractions for attack speed, move speed, damage reduction and damage dealt, critical
/// chance and damage, percent penetration, life steal, omnivamp, tenacity and slow resist; flat
/// for the rest.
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
    /// A fraction added to the chance.
    CritChance,
    /// Added to the multiplier of a critical strike (0.3 is 30% more).
    CritDamage,
    /// Fractions of the target's armor or magic resist that the champion's damage ignores.
    ArmorPenPercent,
    MagicPenPercent,
    Lethality,
    MagicPen,
    LifeSteal,
    Omnivamp,
    Tenacity,
    SlowResist,
    AbilityHaste,
    /// A fraction added to the damage dealt.
    Damage,
    /// A fraction added to the healing the champion gets.
    HealingReceived,
    /// Like `DamageReduction`, for one kind of damage only.
    MagicReduction,
    PhysicalReduction,
    /// Points taken off each hit the champion takes; the second for physical ones only.
    FlatReduction,
    FlatPhysicalReduction,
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
