//! The items the planner knows, keyed by id so every walk over them has one order.

mod item;
mod legal;
mod recipe;

use std::collections::BTreeMap;

use gamedata::gear::ItemSheet;

pub use item::{Item, Kind};
pub(crate) use recipe::Node;

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    items: BTreeMap<u32, Item>,
}

impl Catalog {
    pub fn new(sheets: &[ItemSheet]) -> Catalog {
        let mut items: BTreeMap<u32, Item> = sheets
            .iter()
            .map(|sheet| (sheet.id, Item::from_sheet(sheet)))
            .collect();
        let turns: Vec<(u32, u32)> = items
            .values()
            .filter_map(|item| Some((item.growth.as_ref()?.becomes?, item.id)))
            .collect();
        for (into, from) in turns {
            if let Some(item) = items.get_mut(&into) {
                item.source = Some(from);
            }
        }
        Catalog { items }
    }

    pub fn get(&self, id: u32) -> Option<&Item> {
        self.items.get(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    pub fn price(&self, id: u32) -> f64 {
        self.get(id).map_or(0.0, |item| item.price)
    }

    pub(crate) fn kind(&self, id: u32) -> Option<Kind> {
        self.get(id).map(|item| item.kind)
    }

    /// Any form of boots, the basic pair included.
    pub fn is_boots(&self, id: u32) -> bool {
        matches!(
            self.kind(id),
            Some(Kind::Boots | Kind::BootsUpgrade | Kind::BasicBoots)
        )
    }

    /// The pair that all the others are made from.
    pub fn basic_boots(&self) -> Option<u32> {
        let basic = |item: &&Item| item.kind == Kind::BasicBoots;
        self.iter().find(basic).map(|item| item.id)
    }

    /// Items that stay in the inventory to the end of the match.
    pub fn is_complete(&self, id: u32) -> bool {
        matches!(
            self.kind(id),
            Some(
                Kind::Finished
                    | Kind::Boots
                    | Kind::BootsUpgrade
                    | Kind::Support
                    | Kind::Transformed
            )
        )
    }
}
