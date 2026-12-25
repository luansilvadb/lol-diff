use gamedata::gear::GearStat;

const STATS: usize = GearStat::BasicCooldownRate as usize + 1;

/// Sums of what items, runes, shards and the champion give, one figure per stat.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bag([f64; STATS]);

impl Default for Bag {
    fn default() -> Self {
        Self([0.0; STATS])
    }
}

/// What multiplies between sources instead of adding up.
/// <https://wiki.leagueoflegends.com/en-us/Armor_penetration>, `/Tenacity`, `/Slow_resist`
const COMPOUND: [GearStat; 4] =
    [GearStat::ArmorPenPercent, GearStat::MagicPenPercent, GearStat::Tenacity, GearStat::SlowResist];

impl Bag {
    pub fn get(&self, stat: GearStat) -> f64 {
        self.0.get(stat as usize).copied().unwrap_or(0.0)
    }

    pub fn add(&mut self, stat: GearStat, amount: f64) {
        if let Some(sum) = self.0.get_mut(stat as usize) {
            *sum = if COMPOUND.contains(&stat) { 1.0 - (1.0 - *sum) * (1.0 - amount) } else { *sum + amount };
        }
    }
}
