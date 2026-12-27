use combat::Stats;
use gamedata::kit::Attack;
use gamedata::{Champion, DamageType};

/// A champion at one level, before any gear.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Body {
    pub health: f64,
    pub mana: f64,
    pub armor: f64,
    pub magic_resist: f64,
    pub attack_damage: f64,
    pub move_speed: f64,
    pub health_per_5: f64,
    pub mana_per_5: f64,
    pub attack_range: f64,
    pub base_attack_speed: f64,
    pub attack_speed_ratio: f64,
    /// Bonus attack speed gained with the levels, a fraction.
    pub level_attack_speed: f64,
    pub uses_mana: bool,
    /// The reserve and what comes back to it in 5 seconds of whoever pays with energy instead.
    pub energy: Option<(f64, f64)>,
    /// Which way adaptive force goes when nothing decides it.
    pub adaptive_physical: bool,
}

/// Levels gained count for less at first and for more later.
/// <https://wiki.leagueoflegends.com/en-us/Champion_statistic>
pub(crate) fn grown(per_level: f64, level: u8) -> f64 {
    let gained = f64::from(level.max(1) - 1);
    per_level * gained * (0.7025 + 0.0175 * gained)
}

impl Body {
    pub fn at(champion: &Champion, attack: &Attack, level: u8) -> Self {
        let stat = |name: &str| champion.stats.get(name).copied().unwrap_or(0.0);
        let at_level = |base: &str, per_level: &str| stat(base) + grown(stat(per_level), level);
        let uses_mana = champion.resource == "MANA";
        let of_mana = |amount: f64| if uses_mana { amount } else { 0.0 };
        Self {
            health: at_level("hp", "hpperlevel"),
            mana: of_mana(at_level("mp", "mpperlevel")),
            armor: at_level("armor", "armorperlevel"),
            magic_resist: at_level("spellblock", "spellblockperlevel"),
            attack_damage: at_level("attackdamage", "attackdamageperlevel"),
            move_speed: stat("movespeed"),
            health_per_5: at_level("hpregen", "hpregenperlevel"),
            mana_per_5: of_mana(at_level("mpregen", "mpregenperlevel")),
            attack_range: attack.range,
            // Where nothing else raises it, the base itself grows.
            base_attack_speed: attack.base_attack_speed
                * (1.0 + grown(attack.base_growth_per_level.unwrap_or(0.0), level)),
            attack_speed_ratio: attack.attack_speed_ratio,
            level_attack_speed: grown(attack.attack_speed_per_level, level),
            uses_mana,
            energy: (champion.resource == "ENERGY").then(|| (stat("mp"), stat("mpregen"))),
            adaptive_physical: champion.damage_type == DamageType::Ad,
        }
    }

    /// Energy only joins the stats of the finished fighter, in the reserve abilities are paid from:
    /// until then, whatever an item or a formula says of mana means nothing to who has none.
    pub fn with_energy(&self, stats: Stats) -> Stats {
        match self.energy {
            Some((energy, back)) => Stats { mana: energy, base_mana: energy, mana_per_5: back, ..stats },
            None => stats,
        }
    }
}
