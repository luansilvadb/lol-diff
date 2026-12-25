/// Attributes granted during a fight, by a stack or by an ally's aura.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Bonus {
    /// Counts as bonus attack damage.
    pub attack_damage: f64,
    pub ability_power: f64,
    /// Share of bonus attack speed.
    pub attack_speed: f64,
    pub armor: f64,
    pub magic_resist: f64,
    /// Share of extra damage dealt.
    pub damage_share: f64,
    /// Share of extra movement speed.
    pub move_speed: f64,
    pub heal_shield_power: f64,
    /// Share of damage taken away.
    pub damage_reduction: f64,
    /// Bonus health.
    pub health: f64,
    pub flat_move_speed: f64,
    pub lethality: f64,
    pub armor_pen: f64,
    pub magic_pen_flat: f64,
    pub magic_pen: f64,
    pub crit_chance: f64,
    /// Added to the multiplier of a critical strike.
    pub crit_damage: f64,
    pub life_steal: f64,
    pub omnivamp: f64,
    pub ability_haste: f64,
    pub tenacity: f64,
    pub slow_resist: f64,
    pub healing_received: f64,
}
