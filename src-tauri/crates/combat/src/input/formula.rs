//! An amount as a sum of terms, each a coefficient times a stat of the user or of the target.
//! Curves over level, ranks and counts kept from earlier in the match are numbers by the time they
//! get here: the caller multiplies them into the coefficient.

/// An amount worked out during the fight.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Formula {
    pub flat: f64,
    /// Added once for every level above the first.
    pub per_level: f64,
    /// Multiplies the stacks the user holds from all its stacking effects.
    pub per_stack: f64,
    pub terms: Vec<Term>,
    /// Bounds of the whole sum: a minimum damage, a cap.
    pub floor: Option<f64>,
    pub ceiling: Option<f64>,
}

/// `coef × stat`, optionally times a second stat ("x% of max health per 100 ability power").
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Term {
    pub coef: f64,
    pub stat: Stat,
    pub scope: Scope,
    /// Reads the unit it lands on instead of the user.
    pub target: bool,
    pub times: Option<(Stat, Scope, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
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
    /// Total is attacks per second; bonus is the share added by items, levels and buffs.
    AttackSpeed,
    MoveSpeed,
    CritChance,
    CritDamage,
    Lethality,
    AttackRange,
    LifeSteal,
    /// What is left of a cooldown after haste: 1 without any.
    CooldownMultiplier,
    /// What the same use of the ability has just dealt: a heal that is a share of damage.
    DamageDealt,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd)]
pub enum Scope {
    #[default]
    Total,
    Base,
    Bonus,
}

impl Formula {
    pub fn flat(value: f64) -> Self {
        Self {
            flat: value,
            ..Self::default()
        }
    }

    /// Adds `coef` times a stat of the user.
    pub fn plus(self, stat: Stat, scope: Scope, coef: f64) -> Self {
        self.with(stat, scope, false, coef)
    }

    /// Adds `coef` times a stat of whom it lands on.
    pub fn plus_target(self, stat: Stat, scope: Scope, coef: f64) -> Self {
        self.with(stat, scope, true, coef)
    }

    fn with(mut self, stat: Stat, scope: Scope, target: bool, coef: f64) -> Self {
        self.terms.push(Term {
            coef,
            stat,
            scope,
            target,
            times: None,
        });
        self
    }
}
