/// Final attributes of a fighter. Shares are 0..=1 (0.3 means 30%).
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Stats {
    /// Maximum health.
    pub health: f64,
    pub armor: f64,
    pub magic_resist: f64,
    pub base_attack_damage: f64,
    pub bonus_attack_damage: f64,
    pub ability_power: f64,
    /// Attacks per second with every permanent bonus; 0 for a fighter that never attacks.
    pub attack_speed: f64,
    /// What each point of bonus attack speed gained during the fight multiplies.
    pub attack_speed_ratio: f64,
    pub crit_chance: f64,
    /// Damage multiplier of a critical strike (2.0 without items).
    pub crit_damage: f64,
    /// The chance to crit is already spread over every attack, none of them any bigger: a cut on
    /// critical strikes takes its part of that many of them.
    pub even_crits: bool,
    pub ability_haste: f64,
    /// Flat armor penetration.
    pub lethality: f64,
    pub armor_pen: f64,
    pub magic_pen_flat: f64,
    pub magic_pen: f64,
    pub life_steal: f64,
    pub omnivamp: f64,
    pub tenacity: f64,
    pub slow_resist: f64,
    pub move_speed: f64,
    pub attack_range: f64,
    pub mana: f64,
    pub mana_per_5: f64,
    pub health_per_5: f64,
    pub heal_shield_power: f64,
    /// Share added to the heals and shields it receives.
    pub healing_received: f64,
    // The five below are read only by formulas that ask for the base or bonus part of a stat.
    pub base_health: f64,
    pub base_armor: f64,
    pub base_magic_resist: f64,
    pub base_mana: f64,
    pub base_move_speed: f64,
    /// Share of attack speed added by items, levels and buffs.
    pub bonus_attack_speed: f64,
}

impl Default for Stats {
    /// A bare body: callers fill in only what the fighter has.
    fn default() -> Self {
        Self {
            health: 1000.0,
            armor: 0.0,
            magic_resist: 0.0,
            base_attack_damage: 0.0,
            bonus_attack_damage: 0.0,
            ability_power: 0.0,
            attack_speed: 0.0,
            attack_speed_ratio: 0.625,
            crit_chance: 0.0,
            crit_damage: 2.0,
            even_crits: false,
            ability_haste: 0.0,
            lethality: 0.0,
            armor_pen: 0.0,
            magic_pen_flat: 0.0,
            magic_pen: 0.0,
            life_steal: 0.0,
            omnivamp: 0.0,
            tenacity: 0.0,
            slow_resist: 0.0,
            move_speed: 330.0,
            attack_range: 125.0,
            mana: 0.0,
            mana_per_5: 0.0,
            health_per_5: 0.0,
            heal_shield_power: 0.0,
            healing_received: 0.0,
            base_health: 0.0,
            base_armor: 0.0,
            base_magic_resist: 0.0,
            base_mana: 0.0,
            base_move_speed: 0.0,
            bonus_attack_speed: 0.0,
        }
    }
}
