//! What a bag cost, and how much of that went into plain numbers.

use advisor::{Catalog, Kind};
use fighters::Sheets;
use gamedata::gear::GearStat;

/// Gold a point costs in the plainest part that gives it. Whoever fights better for a point does
/// not change what it costs.
const DAMAGE: [(GearStat, f64); 5] = [
    (GearStat::AttackDamage, 35.0),
    (GearStat::AbilityPower, 20.0),
    (GearStat::AttackSpeed, 2500.0),
    (GearStat::CritChance, 4000.0),
    (GearStat::Lethality, 56.0),
];
const DEFENSE: [(GearStat, f64); 3] = [
    (GearStat::Health, 2.667),
    (GearStat::Armor, 20.0),
    (GearStat::MagicResist, 20.0),
];

/// A bag as the shop sees it, in thousands of gold.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub price: f64,
    pub defense: f64,
    pub damage: f64,
    /// Finished items, boots aside.
    pub finished: f64,
}

pub fn in_stats(sheets: &Sheets, catalog: &Catalog, items: &[u32]) -> Stats {
    let mut out = Stats::default();
    for sheet in items
        .iter()
        .filter_map(|&id| sheets.items().find(|item| item.id == id))
    {
        let gold = |all: &[(GearStat, f64)]| -> f64 {
            let all = all.iter();
            all.map(|(stat, price)| sheet.stats.get(stat).unwrap_or(&0.0) * price / 1000.0)
                .sum()
        };
        out.price += catalog.price(sheet.id) / 1000.0;
        out.defense += gold(&DEFENSE);
        out.damage += gold(&DAMAGE);
        let finished = catalog
            .get(sheet.id)
            .is_some_and(|item| item.kind == Kind::Finished);
        out.finished += f64::from(u8::from(finished));
    }
    out
}
