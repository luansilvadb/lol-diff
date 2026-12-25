//! A sheet for every item the app sells, and for the ones only reached by growing one of them.

mod base;
mod effects;
mod recipes;
mod stats;

use gamedata::gear::{Category, GearStat, ItemSheet};
use serde_json::Value as Json;

use crate::detect::{self, Finding};
use crate::record::Record;
use crate::sources::Sources;

struct Listed {
    id: u32,
    name: String,
    category: Category,
    total: u32,
    into: Vec<u32>,
}

// Gold is whole, whether the file wrote it so or as a float.
fn whole(value: Option<&Json>) -> u32 {
    value.and_then(Json::as_f64).map_or(0, |gold| gold.round() as u32)
}

fn listed(app: &Json) -> Vec<Listed> {
    let text = |item: &Json, field: &str| item.get(field).and_then(Json::as_str).unwrap_or_default().to_string();
    let items = app.as_array().into_iter().flatten();
    items
        .filter_map(|item| {
            let into = item.get("into").and_then(Json::as_array);
            Some(Listed {
                id: u32::try_from(item.get("id")?.as_u64()?).ok()?,
                name: text(item, "nameEn"),
                category: base::category(&text(item, "category"))?,
                total: whole(item.pointer("/gold/total")),
                into: into.into_iter().flatten().filter_map(Json::as_u64).filter_map(|v| v.try_into().ok()).collect(),
            })
        })
        .collect()
}

fn localized(sources: &Sources, node: &Json, pointer: &str) -> Option<String> {
    let key = node.pointer(pointer).and_then(Json::as_str)?;
    let text = sources.strings.get(key)?;
    Some(sources.strings.expand(text).text)
}

fn sheet(sources: &Sources, item: &Listed, findings: &mut Vec<Finding>) -> Option<ItemSheet> {
    let node = sources.items.get(format!("Items/{}", item.id))?;
    let mut record = Record::item(node);
    record.aimed = base::aimed(sources, item.id, node);
    let tooltip = localized(sources, node, "/mItemDataClient/mShopTooltip").unwrap_or_default();
    let read = effects::read(&record, &item.name, &tooltip);
    let (mut stats, unknown) = stats::read(node);
    if let Some(gold) = record.value("GP10") {
        stats.insert(GearStat::GoldPer10, gold);
    }
    let mut out = read.out;
    out.unresolved.extend(unknown);
    if tooltip.is_empty() {
        out.unresolved(&item.name, "the strings hold no tooltip for it");
    }
    let sheet = ItemSheet {
        id: item.id,
        name: item.name.clone(),
        category: item.category,
        price: item.total,
        combine: whole(node.get("price")),
        from: base::ids(node, "recipeItemLinks"),
        into: item.into.clone(),
        limits: base::limits(&sources.items, node),
        ranged_only: base::ranged_only(node),
        stats,
        pieces: out.pieces,
        growth: out.growth,
        utility: out.utility,
        unresolved: out.unresolved,
        review: out.review,
    };
    let mut used = read.used;
    used.insert("gp10".to_string());
    findings.extend(detect::item(sources, &sheet, &record, &used, &read.blocks));
    Some(sheet)
}

pub fn read(sources: &Sources, findings: &mut Vec<Finding>) -> Vec<ItemSheet> {
    let listed = listed(&sources.app_items);
    let owned: Vec<u32> = listed.iter().map(|item| item.id).collect();
    let grown = base::transformations(&sources.items, &owned);
    let mut sheets: Vec<ItemSheet> = Vec::new();
    for item in &listed {
        match sheet(sources, item, findings) {
            Some(sheet) => sheets.push(sheet),
            None => findings.push(Finding::new(&item.name, "the game files hold no record for this item")),
        }
    }
    for (id, from) in grown {
        let Some(node) = sources.items.get(format!("Items/{id}")) else { continue };
        let Some(source) = sheets.iter_mut().find(|sheet| sheet.id == from) else { continue };
        source.into.push(id);
        source.growth.iter_mut().for_each(|growth| growth.becomes = Some(id));
        let name = localized(sources, node, "/mDisplayName").unwrap_or_else(|| id.to_string());
        let item = Listed { id, name, category: Category::Transformed, total: source.price, into: Vec::new() };
        if let Some(mut sheet) = sheet(sources, &item, findings) {
            sheet.combine = 0;
            sheet.from = vec![from];
            sheets.push(sheet);
        }
    }
    sheets.sort_by_key(|sheet| sheet.id);
    sheets
}
