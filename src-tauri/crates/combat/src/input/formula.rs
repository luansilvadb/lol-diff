/// An amount written as a linear formula over the one who uses it and the one it lands on.
/// Every field is a ratio, except `flat` and `per_level`.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Formula {
    pub flat: f64,
    /// Added once for every level above the first.
    pub per_level: f64,
    pub total_ad: f64,
    pub bonus_ad: f64,
    pub ability_power: f64,
    pub own_health: f64,
    pub own_armor: f64,
    pub own_magic_resist: f64,
    /// Multiplies the stacks the user holds from all its stacking effects.
    pub per_stack: f64,
    pub target_max_health: f64,
    pub target_current_health: f64,
    pub target_missing_health: f64,
}

impl Formula {
    pub fn flat(value: f64) -> Self {
        Self {
            flat: value,
            ..Self::default()
        }
    }
}
