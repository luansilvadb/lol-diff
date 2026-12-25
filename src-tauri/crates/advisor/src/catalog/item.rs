//! One item as the planner sees it: price, recipe, exclusivity and what grows.

use gamedata::gear::{Category, GearStat, Growth, ItemSheet, UtilityKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A final purchase: legendaries and the epics that end a recipe.
    Finished,
    Boots,
    BootsUpgrade,
    BasicBoots,
    Component,
    Starter,
    Jungle,
    Support,
    /// What another item turned into.
    Transformed,
    /// Consumables and trinkets: they come and go and are left out.
    Extra,
}

/// Percent move speed is turned into points over this base, close to every champion's.
const BASE_SPEED: f64 = 340.0;

#[derive(Clone, Debug)]
pub struct Item {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    pub price: f64,
    pub combine: f64,
    pub from: Vec<u32>,
    /// Only a champion who attacks from range can buy it.
    pub ranged_only: bool,
    /// Move speed that helps between fights, in points.
    pub speed: f64,
    pub(crate) limits: Vec<(String, u8)>,
    pub(crate) passives: Vec<String>,
    pub(crate) growth: Option<Growth>,
    /// The item this one turned out of.
    pub(crate) source: Option<u32>,
}

impl Item {
    pub(crate) fn from_sheet(sheet: &ItemSheet) -> Item {
        let boots = sheet.limits.iter().any(|limit| limit.group == "Boots");
        let kind = match sheet.category {
            Category::Legendary | Category::Epic => Kind::Finished,
            Category::Boots => Kind::Boots,
            Category::BootsUpgrade => Kind::BootsUpgrade,
            Category::Component if boots => Kind::BasicBoots,
            Category::Component => Kind::Component,
            // Long Sword and Dark Seal are opening buys that recipes are made of.
            Category::Starter if !sheet.into.is_empty() => Kind::Component,
            Category::Starter => Kind::Starter,
            Category::Jungle => Kind::Jungle,
            Category::Support => Kind::Support,
            Category::Transformed => Kind::Transformed,
            Category::Consumable | Category::Trinket => Kind::Extra,
        };
        let mut passives: Vec<String> = sheet.pieces.iter().map(|p| p.name.clone()).collect();
        passives.sort();
        passives.dedup();
        Item {
            id: sheet.id,
            name: sheet.name.clone(),
            kind,
            price: f64::from(sheet.price),
            combine: f64::from(sheet.combine),
            from: sheet.from.clone(),
            ranged_only: sheet.ranged_only,
            speed: speed_of(sheet),
            limits: sheet
                .limits
                .iter()
                .map(|l| (l.group.clone(), l.max))
                .collect(),
            passives,
            growth: sheet.growth.first().cloned(),
            source: None,
        }
    }

    pub(crate) fn growth(&self, ranged: bool) -> Option<&Growth> {
        let growth = self.growth.as_ref()?;
        match &growth.ranged {
            Some(other) if ranged => Some(other),
            _ => Some(growth),
        }
    }
}

fn speed_of(sheet: &ItemSheet) -> f64 {
    let flat = sheet
        .stats
        .get(&GearStat::MoveSpeed)
        .copied()
        .unwrap_or(0.0);
    let share = sheet.stats.get(&GearStat::MoveSpeedPercent);
    let between: f64 = sheet
        .utility
        .iter()
        .filter(|u| u.kind == UtilityKind::OutOfCombatSpeed)
        .filter_map(|u| u.amount.as_ref())
        .map(|formula| formula.value(1, 1, &|_| 0.0))
        .sum();
    flat + share.copied().unwrap_or(0.0) * BASE_SPEED + between
}
