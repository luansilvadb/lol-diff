//! A judge made of item stats alone: damage that multiplies, against how long I last.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use advisor::{Held, Judge, Scene};
use gamedata::gear::{Gear, GearStat, Stats};

pub struct StandIn {
    stats: BTreeMap<u32, Stats>,
    marksman: bool,
    cost: Duration,
}

impl StandIn {
    fn new(gear: &Gear, marksman: bool, micros: u64) -> Self {
        StandIn {
            stats: gear.items.iter().map(|i| (i.id, i.stats.clone())).collect(),
            marksman,
            cost: Duration::from_micros(micros),
        }
    }

    pub fn mage(gear: &Gear, micros: u64) -> Self {
        Self::new(gear, false, micros)
    }

    pub fn marksman(gear: &Gear, micros: u64) -> Self {
        Self::new(gear, true, micros)
    }
}

impl Judge for StandIn {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        let begun = Instant::now();
        let sum = |stat: GearStat| -> f64 {
            held.items()
                .iter()
                .filter_map(|item| self.stats.get(&item.id)?.get(&stat))
                .sum()
        };
        use GearStat::*;
        let haste = 1.0 + sum(AbilityHaste) / 200.0;
        let damage = if self.marksman {
            let crit = sum(CritChance).min(1.0) * (0.75 + sum(CritDamage));
            (70.0 + sum(AttackDamage))
                * (1.0 + sum(AttackSpeed))
                * (1.0 + crit)
                * (1.0 + sum(ArmorPenPercent) * 0.8 + sum(Lethality) / 150.0)
        } else {
            (100.0 + sum(AbilityPower) + sum(Mana) / 40.0)
                * haste
                * (1.0 + sum(MagicPenPercent) * 0.8 + sum(MagicPen) / 120.0)
        };
        let health = 1800.0 + sum(Health) + 30.0 * minute;
        let resist = 1.0 + (sum(Armor) + sum(MagicResist)) / 200.0;
        let lasts = health * resist * (1.0 + sum(LifeSteal) + sum(Omnivamp));
        let tough = match scene {
            Scene::Lane => 0.35,
            Scene::Encounter => 0.45,
            Scene::Teamfight => 0.25,
        };
        let base = if self.marksman { 70.0 } else { 100.0 };
        let margin = 12.0 * (damage / base).powf(1.0 - tough) * (lasts / 1800.0).powf(tough) - 12.0;
        while begun.elapsed() < self.cost {
            std::hint::spin_loop();
        }
        margin
    }
}
