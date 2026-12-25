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
}
