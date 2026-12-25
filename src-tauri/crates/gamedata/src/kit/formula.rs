//! A number worked out during a fight, without any text: a sum of terms, each a per-rank
//! coefficient, maybe times a curve over the champion's level, times stats; the sum maybe bounded.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Formula {
    #[serde(rename = "t", default, skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<Term>,
    /// Bounds of the sum, per rank like the coefficients; empty when unbounded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub min: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub max: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Term {
    /// One value, or one per rank of the ability.
    #[serde(rename = "c")]
    pub coef: Vec<f64>,
    /// Multiplier at champion levels 1 to 20; empty when the level does not matter.
    #[serde(rename = "l", default, skip_serializing_if = "Vec::is_empty")]
    pub level: Vec<f64>,
    /// All multiplied into the term.
    #[serde(rename = "x", default, skip_serializing_if = "Vec::is_empty")]
    pub factors: Vec<Factor>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Factor {
    Stat(StatRef),
    /// A count the fight keeps (a champion's stacks), named as the game names it.
    Stacks(String),
    /// A bounded formula that multiplies the rest of the term.
    Part(Box<Formula>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatRef {
    pub stat: Stat,
    #[serde(default)]
    pub scope: Scope,
    /// The stat of the unit being hit, not of the champion.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub target: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stat {
    AbilityPower,
    AttackDamage,
    Armor,
    MagicResist,
    Health,
    CurrentHealth,
    MissingHealth,
    /// 0..1 of the maximum health.
    CurrentHealthFraction,
    MissingHealthFraction,
    Mana,
    /// Total is attacks per second; bonus is the fraction added by items, levels and buffs.
    AttackSpeed,
    MoveSpeed,
    CritChance,
    /// The multiplier of a critical strike: 2.0, or more with items.
    CritDamage,
    Lethality,
    AttackRange,
    LifeSteal,
    /// What is left of a cooldown after haste: 1 without any.
    CooldownMultiplier,
    /// What the hit this heals from has just dealt.
    DamageDealt,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scope {
    #[default]
    Total,
    Base,
    Bonus,
}

impl Formula {
    /// `rank` and `level` start at 1. `factor` answers stats and stacks; parts are worked out here.
    pub fn value(&self, rank: u8, level: u8, factor: &dyn Fn(&Factor) -> f64) -> f64 {
        let at = |list: &[f64], n: u8| list.get(usize::from(n.max(1)) - 1).or(list.last()).copied();
        let sum: f64 = self
            .terms
            .iter()
            .map(|term| {
                let base =
                    at(&term.coef, rank).unwrap_or(0.0) * at(&term.level, level).unwrap_or(1.0);
                term.factors.iter().fold(base, |product, f| match f {
                    Factor::Part(part) => product * part.value(rank, level, factor),
                    other => product * factor(other),
                })
            })
            .sum();
        let floored = at(&self.min, rank).map_or(sum, |min| sum.max(min));
        at(&self.max, rank).map_or(floored, |max| floored.min(max))
    }
}
