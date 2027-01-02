//! A plan as the build the screens draw.

use super::plan::{plan, Choice, Plan};
use super::question::Match;
use crate::attributes::ItemNumbers;
use crate::js::or_zero;
use crate::live::{best_purchase, is_finished_boots};
use crate::screens::named_stats;
use crate::{
    plan_item, Boots, Build, BuildItem, Db, EngineError, Field, NextPurchase, Part, RecommendedRunes, SkillOrder, Spells,
    Starter, TextKey,
};

/// The first items are what a build is about.
const CORE: usize = 3;
const START_GOLD: f64 = 500.0;
const HEALTH_POTION: u32 = 2003;
const ABILITIES: [&str; 3] = ["Q", "W", "E"];

/// What a player of a running match has to spend.
pub(crate) struct Inventory {
    /// What can go into an item, the boots nobody lists too.
    pub parts: Vec<Option<f64>>,
    pub gold: f64,
}

// The rest of the first gold goes into potions.
fn starters(db: &Db, start: u32) -> Vec<Starter> {
    let price = |id: u32| db.item(id).map(|item| or_zero(item.gold("total")));
    let Some(paid) = price(start) else { return Vec::new() };
    let potion = price(HEALTH_POTION).filter(|&price| price > 0.0);
    let potions = potion.map_or(0.0, |price| ((START_GOLD - paid) / price).floor());
    let mut all = vec![Starter { id: start, count: 1 }];
    if potions >= 1.0 {
        all.push(Starter { id: HEALTH_POTION, count: potions as u32 });
    }
    all
}

// None without a page, or with a rune this base does not have.
fn runes(db: &Db, runes: &[u32], shards: &[u32]) -> Option<RecommendedRunes> {
    let tree = |place: usize| {
        let id = runes.get(place)?;
        db.runes().trees.iter().find(|tree| tree.slots.iter().flatten().any(|rune| rune.id == *id)).map(|tree| tree.id)
    };
    Some(RecommendedRunes {
        primary_style_id: tree(0)?,
        // The first tree has the keystone and three more.
        sub_style_id: tree(4)?,
        selected_perk_ids: runes.iter().chain(shards).copied().collect(),
    })
}

fn skills(levels: &str) -> SkillOrder {
    if levels.is_empty() {
        return SkillOrder::default();
    }
    let mut max: Vec<String> = ABILITIES.map(String::from).into();
    max.sort_by_key(|ability| levels.rfind(ability.as_str()));
    SkillOrder { max, levels: Some(levels.chars().map(String::from).collect()) }
}

fn next(db: &Db, game: &Match, plan: &Plan, inventory: &Inventory) -> Result<Option<NextPurchase>, EngineError> {
    // Boots that are not sold yet are nothing to go for.
    let sold = |choice: &&Choice| !(game.boots_wait && is_finished_boots(db, f64::from(choice.id)));
    let Some(choice) = plan.order.iter().find(sold) else { return Ok(None) };
    let tree = plan_item(db, choice.id, &inventory.parts)?;
    let part = |part: &crate::live::PlanNode| Part { id: part.id, owned: part.owned, cost: part.cost };
    Ok(Some(NextPurchase {
        id: choice.id,
        cost: tree.cost,
        buy: best_purchase(&tree, inventory.gold),
        parts: tree.children.iter().map(part).collect(),
        reasons: Some(choice.why.clone()),
    }))
}

/// `inventory` in a running match only.
pub(crate) fn build_of(db: &Db, game: &Match, inventory: Option<&Inventory>) -> Result<Build, EngineError> {
    let id = &game.me.champion;
    let champion = db.champion(id).ok_or_else(|| EngineError::UnknownChampion(id.clone()))?;
    let plan = plan(db, game);
    let start = plan.start.clone().unwrap_or_default();
    let held = plan.held.iter().filter(|id| db.item(**id).is_some()).map(|id| (*id, Vec::new(), true));
    let whole = held.chain(plan.order.iter().map(|choice| (choice.id, choice.why.clone(), false)));
    let is_boots = |id: u32| is_finished_boots(db, f64::from(id));
    let item = |id: u32, reasons: Vec<TextKey>, owned: Option<bool>| BuildItem { id, stats: Some(named_stats(db, id)), owned, reasons };
    let (boots, items): (Vec<_>, Vec<_>) = whole.partition(|(id, ..)| is_boots(*id));
    let order: Vec<u32> = plan.held.iter().copied().filter(|id| db.item(*id).is_some()).chain(plan.order.iter().map(|one| one.id)).collect();
    let mut items = items.into_iter().map(|(id, why, owned)| item(id, why, inventory.map(|_| owned)));
    let core: Vec<BuildItem> = items.by_ref().take(CORE).collect();
    let later: Vec<BuildItem> = items.collect();
    Ok(Build {
        champion_id: champion.id.clone(),
        enemy_id: game.rival().map(|rival| rival.champion.clone()),
        role: game.me.lane.clone(),
        starters: starters(db, start.start),
        boots: boots.into_iter().next().map(|(id, reasons, _)| Boots {
            id,
            upgrade: db.item(id).and_then(|item| item.into.first().copied()),
            reasons,
        }),
        situational: plan.others.iter().map(|one| item(one.id, one.why.clone(), None)).collect(),
        full: core.iter().chain(&later).map(|item| item.id).collect(),
        core,
        later,
        order,
        runes: runes(db, &start.runes, &start.shards),
        spells: Spells { ids: start.spells.clone() },
        skills: skills(&start.skills),
        next: match inventory {
            Some(inventory) => Field::from(next(db, game, &plan, inventory)?),
            None => Field::Absent,
        },
    })
}
