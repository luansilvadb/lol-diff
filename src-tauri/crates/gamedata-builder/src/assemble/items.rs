//! The shop items of Summoner's Rift, with their effects and numbers from the game's files.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use gamedata::{GoldValue, Item, ItemEffectText, OrderedMap};

use super::category::item_category;
use super::item_effects::{self, Effects};
use super::item_tally::Tally;
use crate::model::{ClientItem, GameItem, GameItems};
use crate::{js, text, Error, Result};

/// Ids from here on are the items of other modes, under numbers of their own.
const OTHER_MODES: u32 = 10_000;
/// A shop this large without one record naming its share means the field is gone.
const ENOUGH_TO_TELL: usize = 20;

/// Per app language, the effects of each item that has them.
pub type ShopEffects = BTreeMap<&'static str, BTreeMap<u32, Vec<ItemEffectText>>>;
/// Per app language, the passives and actives of each item as the game's tooltip tells them.
pub type ShopPassives = BTreeMap<&'static str, BTreeMap<u32, String>>;

pub struct Shop {
    pub items: Vec<Item>,
    pub effects: ShopEffects,
    pub passives: ShopPassives,
}

fn is_sold(item: &ClientItem, rift: &HashSet<u32>) -> bool {
    item.id < OTHER_MODES
        && rift.contains(&item.id)
        && item.in_store
        && item.required_champion.is_empty()
        && item.required_ally.is_empty()
}

fn gold(item: &ClientItem, record: Option<&GameItem>) -> OrderedMap<GoldValue> {
    // An item without a record is tallied as missing, and pays back the usual share meanwhile.
    let share = record.map_or_else(|| GameItem::default().sell_back(), GameItem::sell_back);
    [
        ("base", GoldValue::Amount(item.price)),
        ("purchasable", GoldValue::Flag(true)),
        ("total", GoldValue::Amount(item.price_total)),
        ("sell", GoldValue::Amount(js::round(item.price_total * share))),
    ]
    .map(|(name, value)| (name.to_string(), value))
    .into_iter()
    .collect()
}

struct Reader<'a> {
    all: &'a HashMap<u32, ClientItem>,
    records: HashMap<String, GameItem>,
    game: &'a GameItems,
    tally: Tally,
}

impl Reader<'_> {
    fn item(&mut self, found: &ClientItem) -> (Item, Effects) {
        let id = found.id.to_string();
        let mut features = text::item_features(found);
        let label = format!("{id} ({})", found.name);
        let effects = item_effects::read(&label, &mut features, &id, &self.records, self.game, &mut self.tally);
        // The files list these in no order: cheapest first, then by id, stays the same.
        let price = |id: &u32| self.all.get(id).map_or(0.0, |item| item.price_total);
        let mut into = found.to.clone();
        into.sort_by(|a, b| price(a).total_cmp(&price(b)).then(a.cmp(b)));
        let item = Item {
            id: found.id,
            name_en: found.name.clone(),
            gold: gold(found, self.records.get(&id)),
            tags: found.categories.clone(),
            from: found.from.clone(),
            into,
            category: item_category(found, self.all).to_string(),
            alone: Vec::new(),
            becomes: Vec::new(),
            features,
            icon: format!("img/item/{id}.png"),
        };
        (item, effects)
    }
}

// A group of several items of the shop keeps them apart. One of a single item holds its copies: those
// of other modes, and what it turns into.
fn read_groups(items: &mut [Item], groups: &BTreeMap<String, BTreeSet<u32>>) {
    let sold: HashSet<u32> = items.iter().map(|item| item.id).collect();
    for item in items {
        for (name, members) in groups.iter().filter(|(_, members)| members.contains(&item.id)) {
            if members.iter().filter(|id| sold.contains(id)).count() > 1 {
                item.alone.push(name.clone());
            } else {
                let copies = members.iter().filter(|id| **id != item.id && **id < OTHER_MODES);
                item.becomes.extend(copies);
            }
        }
    }
}

/// Cheapest first; items of one price stay in the order of their ids.
pub fn items(
    all: &HashMap<u32, ClientItem>,
    rift: &HashSet<u32>,
    game: &GameItems,
    warnings: &mut Vec<String>,
) -> Result<Shop> {
    let mut sold: Vec<&ClientItem> = all.values().filter(|item| is_sold(item, rift)).collect();
    sold.sort_by(|a, b| a.price_total.total_cmp(&b.price_total).then(a.id.cmp(&b.id)));
    let ids: Vec<String> = sold.iter().map(|item| item.id.to_string()).collect();
    let records = game.file.records(&game.url, &ids.iter().collect::<Vec<_>>(), warnings)?;
    sold.retain(|item| !records.get(&item.id.to_string()).is_some_and(GameItem::hidden));
    if sold.len() >= ENOUGH_TO_TELL && records.values().all(|record| record.stated_sell_back().is_none()) {
        let reason = "no shop item record has a sellBackModifier".into();
        return Err(Error::Shape { url: game.url.clone(), reason });
    }
    let mut reader = Reader { all, records, game, tally: Tally::default() };
    let mut items = Vec::with_capacity(sold.len());
    let mut effects = ShopEffects::new();
    let mut passives = ShopPassives::new();
    for found in sold {
        let (item, per_lang) = reader.item(found);
        for (lang, told) in per_lang {
            if let Some(texts) = told.effects.filter(|texts| !texts.is_empty()) {
                effects.entry(lang).or_default().insert(item.id, texts);
            }
            if let Some(told) = told.passives.filter(|told| !told.is_empty()) {
                passives.entry(lang).or_default().insert(item.id, told);
            }
        }
        items.push(item);
    }
    warnings.extend(reader.tally.finish(&game.url, items.len())?);
    read_groups(&mut items, &game.file.groups());
    Ok(Shop { items, effects, passives })
}
