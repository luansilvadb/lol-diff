//! Item build recommendation: items scored for the champion and adjusted for the enemy laner and
//! team threats, then picked item by item, each the best next to those already bought or chosen.

use std::collections::HashSet;

use gamedata::Item;

use super::item_scoring::late_item;
use super::score_items::{score_items, Scored};
use super::selection::{grow, pick_situational};
use super::starters::{pick_boots, pick_starters};
use super::synergy::synergy;
use super::weights::weight;
use crate::builds::Setup;
use crate::js::{descending, or_zero};
use crate::live::{next_purchase, purchase_order};
use crate::{Build, BuildClass, BuildItem, BuildRequest, Db, EngineError, Field, ItemStyle, TextKey};

// Boots follow the item style where it changes what the champion needs: Akali (an assassin who
// builds AP) wants Sorcerer's Shoes, Ezreal (a marksman casting spells) wants haste.
fn boots_class(cls: BuildClass, style: ItemStyle) -> BuildClass {
    if style == ItemStyle::CasterAd {
        BuildClass::AssassinAd
    } else {
        // The narrower styles have no class of their own name and keep the champion's.
        style.class().unwrap_or(cls)
    }
}

// Why an item: the enemy situation, the player's history, and what it does with the rest.
fn reasons_for(item: &Item, scored: &[Scored], full: &[&Item], style: ItemStyle) -> Vec<TextKey> {
    let Some(scored) = scored.iter().find(|s| std::ptr::eq(s.item, item)) else { return Vec::new() };
    let others: Vec<&Item> = full.iter().copied().filter(|&x| !std::ptr::eq(x, item)).collect();
    let mut own = scored.sit.clone();
    own.extend(synergy(item, &others, style));
    own.retain(|r| r.v > 0.0);
    own.sort_by(|a, b| descending(a.v, b.v));
    let own = own.into_iter().map(|r| TextKey { key: r.key.to_string(), params: r.params });
    own.chain(scored.learned.iter().cloned()).collect()
}

pub fn recommend_build(db: &Db, req: &BuildRequest) -> Result<Build, EngineError> {
    let setup = Setup::of(db, req)?;
    let Setup { champion: champ, laner, role, cls, style, threats: ref t, .. } = setup;
    let bought = req.owned_items.value().into_iter().flatten().filter_map(|&id| db.item_of(id));
    let owned: HashSet<u32> = bought.filter(|item| item.category == "legendary").map(|item| item.id).collect();

    let scored = score_items(db, champ, style, t, req)?;
    // Items already bought in game stay in the build (first) and are never replaced. In a
    // running match the situation weighs more, so the core adapts too (not only boots).
    let have: Vec<&Item> = scored.iter().filter(|s| owned.contains(&s.item.id)).map(|s| s.item).collect();
    let live = t.live == Some(true);
    let start = grow(&scored, &have, 3, if live { 0.6 } else { 0.15 }, style);
    let mut core: Vec<&Item> = start.iter().copied().take(3).collect();
    // Buy order of the core: owned items first, then % penetration and multiplier items last.
    core.sort_by(|a, b| owned.contains(&b.id).cmp(&owned.contains(&a.id)).then(late_item(a).cmp(&late_item(b))));
    let taken: Vec<&Item> = core.iter().chain(start.iter().skip(3)).copied().collect();
    let situ = pick_situational(&scored, &taken, style);
    // Boots in the slot the game does not report (role quest) leave room for a sixth item.
    let size = if req.hidden_boots.value().is_some() { 6 } else { 5 };
    let mut full = grow(&scored, &taken, size, if live { 0.6 } else { 0.3 }, style);
    full.truncate(size);
    let reasons_of = |item: &Item| reasons_for(item, &scored, &full, style);

    let core_item = |item: &&Item| BuildItem {
        id: item.id,
        stats: Some(scored.iter().find(|s| std::ptr::eq(s.item, *item)).map_or_else(Vec::new, |s| s.top.clone())),
        owned: Some(owned.contains(&item.id)),
        reasons: reasons_of(item),
    };
    let situational_item = |s: &&Scored| BuildItem { id: s.item.id, stats: None, owned: None, reasons: reasons_of(s.item) };
    let mut build = Build {
        starters: pick_starters(db, cls, role, laner),
        boots: pick_boots(db, boots_class(cls, style), t, or_zero(weight(style, "as")) >= 0.8),
        core: core.iter().map(core_item).collect(),
        situational: situ.iter().map(situational_item).collect(),
        full: full.iter().map(|item| item.id).collect(),
        ..setup.build(db, req)?
    };
    build.order = purchase_order(&build.full, build.boots.as_ref());
    // Only a request that lists the items bought (a running match) says what to buy next.
    if let Some(items) = req.owned_items.value() {
        let (gold, hidden) = (req.gold.value().copied(), req.hidden_boots.value());
        let mut next = next_purchase(db, &build.full, build.boots.as_ref(), items, gold, hidden)?;
        if let Some(next) = &mut next {
            if let Some(item) = db.item(next.id) {
                next.reasons = Some(match &build.boots {
                    Some(boots) if item.id == boots.id => vec![TextKey::new(boots.reason.clone().unwrap_or_default())],
                    _ => reasons_of(item),
                });
            }
        }
        build.next = Field::from(next);
    }
    Ok(build)
}
