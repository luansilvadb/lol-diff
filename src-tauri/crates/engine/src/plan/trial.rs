//! Items with something taken out of them, at the same price: what a build loses with one of them in
//! the place of the real one is what that part of it was doing.

use gamedata::gear::{Category, Gear, GearStat, ItemSheet};

// Far above any id of the game.
const STEP: u32 = 10_000_000;

/// What an item is made of, as far as a fight can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Damage,
    Health,
    Resist,
    Haste,
    Effect,
}

pub(super) const PARTS: [Part; 5] = [Part::Damage, Part::Health, Part::Resist, Part::Haste, Part::Effect];

fn part_of(stat: GearStat) -> Option<Part> {
    use GearStat as S;
    match stat {
        S::AttackDamage | S::AbilityPower | S::AdaptiveForce | S::Lethality | S::MagicPen | S::AttackSpeed | S::CritChance
        | S::CritDamage | S::ArmorPenPercent | S::MagicPenPercent => Some(Part::Damage),
        S::Health | S::LifeSteal | S::Omnivamp | S::PhysicalVamp | S::HealthPerSecond | S::BaseHealthRegenPercent => {
            Some(Part::Health)
        }
        S::Armor | S::MagicResist | S::Tenacity | S::SlowResist => Some(Part::Resist),
        S::AbilityHaste | S::BasicHaste | S::UltimateHaste | S::ItemHaste | S::SummonerHaste => Some(Part::Haste),
        _ => None,
    }
}

fn has(item: &ItemSheet, part: Part) -> bool {
    match part {
        Part::Effect => !item.pieces.is_empty() || !item.growth.is_empty(),
        part => item.stats.keys().any(|&stat| part_of(stat) == Some(part)),
    }
}

/// The parts `item` has.
pub(super) fn parts(item: &ItemSheet) -> impl Iterator<Item = Part> + '_ {
    PARTS.into_iter().filter(|&part| has(item, part))
}

/// The same item with nothing in it.
pub(super) fn blank(id: u32) -> u32 {
    id + STEP
}

pub(super) fn without(id: u32, part: Part) -> u32 {
    id + STEP * (2 + part as u32)
}

fn emptied(item: &ItemSheet, id: u32) -> ItemSheet {
    let mut item = ItemSheet { id, ..item.clone() };
    // Two stats of nothing: whoever looks for a part that gives a single stat passes it by.
    item.stats.insert(GearStat::GoldPer10, 0.0);
    item.stats.insert(GearStat::TrinketHaste, 0.0);
    item
}

fn copies(item: &ItemSheet) -> Vec<ItemSheet> {
    let mut nothing = emptied(item, blank(item.id));
    nothing.stats.values_mut().for_each(|amount| *amount = 0.0);
    (nothing.pieces, nothing.growth, nothing.utility) = Default::default();
    let lacking = parts(item).map(|part| {
        let mut copy = emptied(item, without(item.id, part));
        match part {
            Part::Effect => (copy.pieces, copy.growth) = Default::default(),
            part => copy.stats.retain(|&stat, _| part_of(stat) != Some(part)),
        }
        copy
    });
    std::iter::once(nothing).chain(lacking).collect()
}

/// The sheets with a copy of every finished item for each thing that can be taken out of it.
pub(super) fn with_copies(mut gear: Gear) -> Gear {
    let finished = |item: &&ItemSheet| matches!(item.category, Category::Legendary | Category::Epic | Category::Boots);
    let made: Vec<ItemSheet> = gear.items.iter().filter(finished).flat_map(copies).collect();
    gear.items.extend(made);
    gear
}
