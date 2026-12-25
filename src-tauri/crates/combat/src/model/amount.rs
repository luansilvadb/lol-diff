use crate::input::Formula;

/// A formula with the owner's side already resolved. What can change during the fight stays as a
/// coefficient, so no step has to walk the formula again.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Amount {
    pub base: f64,
    /// Per point of attack damage gained during the fight.
    pub per_ad: f64,
    pub per_ap: f64,
    pub per_stack: f64,
    /// Share of the receiver's maximum health.
    pub of_max: f64,
    /// Share of the receiver's current health.
    pub of_current: f64,
}

/// What a fighter gained during the fight that formulas react to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Gained {
    pub ad: f64,
    pub ap: f64,
    pub stacks: f64,
}

/// An amount ready to land: only the receiver is still unknown.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hit {
    pub flat: f64,
    pub of_max: f64,
    pub of_current: f64,
}

impl Amount {
    #[inline]
    pub fn resolve(&self, gained: &Gained) -> Hit {
        Hit {
            flat: self.base
                + self.per_ad * gained.ad
                + self.per_ap * gained.ap
                + self.per_stack * gained.stacks,
            of_max: self.of_max,
            of_current: self.of_current,
        }
    }

    pub fn add(&mut self, other: &Amount) {
        self.base += other.base;
        self.per_ad += other.per_ad;
        self.per_ap += other.per_ap;
        self.per_stack += other.per_stack;
        self.of_max += other.of_max;
        self.of_current += other.of_current;
    }

    pub fn is_zero(&self) -> bool {
        self.base == 0.0
            && self.per_ad == 0.0
            && self.per_ap == 0.0
            && self.per_stack == 0.0
            && self.of_max == 0.0
            && self.of_current == 0.0
    }

    /// Missing health is folded into the other two: `missing = max - current`.
    pub fn from_formula(formula: &Formula, owner: &crate::input::Stats, level: u8) -> Self {
        let f = |value: f64| if value.is_finite() { value } else { 0.0 };
        let total_ad = owner.base_attack_damage + owner.bonus_attack_damage;
        Self {
            base: f(formula.flat)
                + f(formula.per_level) * f64::from(level.max(1) - 1)
                + f(formula.total_ad) * total_ad
                + f(formula.bonus_ad) * owner.bonus_attack_damage
                + f(formula.ability_power) * owner.ability_power
                + f(formula.own_health) * owner.health
                + f(formula.own_armor) * owner.armor
                + f(formula.own_magic_resist) * owner.magic_resist,
            per_ad: f(formula.total_ad) + f(formula.bonus_ad),
            per_ap: f(formula.ability_power),
            per_stack: f(formula.per_stack),
            of_max: f(formula.target_max_health) + f(formula.target_missing_health),
            of_current: f(formula.target_current_health) - f(formula.target_missing_health),
        }
    }
}

impl Hit {
    #[inline]
    pub fn on(&self, max_health: f64, health: f64) -> f64 {
        (self.flat + self.of_max * max_health + self.of_current * health).max(0.0)
    }
}
