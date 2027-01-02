//! What each champion starts from in each lane, by the ids of this patch: the file kept with the
//! code, and what stands in for anything it does not know. A new item enters the lists that hold
//! the ones most like it, and a new champion takes the lists of those most like it. Both enter with
//! a small share, and are told (`Made::news`) for somebody to look at.

mod alike;
mod kept;
mod names;

use std::collections::BTreeMap;

use gamedata::{Champion, Item, LaneStart, Lanes, OrderedMap, Shares, LEAST_SHARE};

use crate::assemble::Records;
use alike::{champion_sides, item_sides, nearest, Sides};
use names::Names;

pub use kept::{Kept, KeptChampion, KeptLane};

/// An item under this price is no finished one, whatever its category.
const FINISHED_GOLD: f64 = 2000.0;
/// How many of the most alike a new item or champion goes by. Played as if each known one had just
/// come out, this is where more of its buyers stop being worth the wrong lists it enters.
const ITEMS_ALIKE: usize = 2;
const CHAMPIONS_ALIKE: usize = 3;
/// The order of abilities most champions follow, for one nobody has counted.
const USUAL_SKILLS: &str = "QWEQQRQWQWRWWEEREE";
/// % of a champion's games from which a lane is one of its own.
const PLAYED: f64 = 1.0;
/// Names told in one line of news.
const TOLD: usize = 8;

pub struct Made {
    pub lanes: Lanes,
    /// What entered by itself or is gone from the game, a line each.
    pub news: Vec<String>,
}

fn told(names: &[String]) -> String {
    let more = names.len().saturating_sub(TOLD);
    let listed = names.iter().take(TOLD).cloned().collect::<Vec<_>>().join(", ");
    if more > 0 { format!("{listed} and {more} more") } else { listed }
}

fn is_finished(item: &Item) -> bool {
    let price = match item.gold.get("total") {
        Some(gamedata::GoldValue::Amount(price)) => *price,
        _ => 0.0,
    };
    item.category == "legendary" && price >= FINISHED_GOLD
}

fn share(shares: &Shares, id: u32) -> f64 {
    shares.iter().find(|(item, _)| *item == id).map_or(0.0, |(_, share)| *share)
}

/// Each new item in every list that holds one of those most like it.
fn enter_items(kept: &Kept, items: &[Item], lanes: &mut Lanes, news: &mut Vec<String>) {
    let finished: Vec<(&Item, Sides)> = items.iter().filter(|item| is_finished(item)).map(|item| (item, item_sides(item))).collect();
    let is_known = |item: &Item| kept.items.contains(&item.name_en);
    for (item, sides) in finished.iter().filter(|(item, _)| !is_known(item)) {
        let known = finished.iter().filter(|(other, _)| is_known(other)).map(|(other, sides)| (*other, sides));
        let like: Vec<&Item> = nearest(sides, known).into_iter().take(ITEMS_ALIKE).collect();
        let mut entered: Vec<(f64, String)> = Vec::new();
        for (champion, lanes) in lanes.iter_mut() {
            for (lane, start) in lanes.iter_mut() {
                let mut most = 0.0_f64;
                for shares in [&mut start.first, &mut start.later] {
                    let theirs = like.iter().map(|like| share(shares, like.id)).fold(0.0, f64::max);
                    if theirs >= LEAST_SHARE {
                        shares.push((item.id, LEAST_SHARE));
                    }
                    most = most.max(theirs);
                }
                if most >= LEAST_SHARE {
                    entered.push((most, format!("{champion} {lane}")));
                }
            }
        }
        entered.sort_by(|a, b| b.0.total_cmp(&a.0));
        let like = like.iter().map(|like| like.name_en.as_str()).collect::<Vec<_>>().join(" and ");
        let entered: Vec<String> = entered.into_iter().map(|(_, lane)| lane).collect();
        news.push(format!("new item {}, like {like}: entered the lists of {}", item.name_en, told(&entered)));
    }
}

/// The lanes of a champion nobody counted: the one it is played in most, or the one its class
/// suggests, and the others where it is played at all.
fn lanes_of(champion: &Champion) -> Vec<String> {
    let rate = |lane: &String| champion.position_rates.as_ref().and_then(|rates| rates.get(lane)).copied().unwrap_or(0.0);
    let played = champion.positions.iter().enumerate();
    played.filter(|(at, lane)| *at == 0 || rate(lane) >= PLAYED).map(|(_, lane)| lane.clone()).collect()
}

fn mean(all: &[&LaneStart], of: impl Fn(&LaneStart) -> &Shares) -> Shares {
    let mut sum: BTreeMap<u32, f64> = BTreeMap::new();
    for (id, share) in all.iter().flat_map(|start| of(start)) {
        *sum.entry(*id).or_default() += share / all.len() as f64;
    }
    let mut shares: Shares = sum.into_iter().collect();
    shares.retain(|(_, share)| *share >= LEAST_SHARE);
    shares.sort_by(|a, b| b.1.total_cmp(&a.1));
    shares
}

/// Those of `lanes` that play the lane, the most like the champion first.
fn like<'a>(sides: &'a BTreeMap<String, Sides>, lanes: &'a Lanes, champion: &str, lane: &str) -> Vec<(&'a String, &'a LaneStart)> {
    let others = lanes.keys().filter(|id| *id != champion && lanes[*id].contains_key(lane));
    let others = others.filter_map(|id| Some((id, sides.get(id)?)));
    let Some(own) = sides.get(champion) else { return Vec::new() };
    nearest(own, others).into_iter().filter_map(|id| Some((id, lanes.get(id)?.get(lane)?))).collect()
}

fn enter_champions(champions: &[Champion], sides: &BTreeMap<String, Sides>, lanes: &mut Lanes, news: &mut Vec<String>) {
    for champion in champions.iter().filter(|champion| lanes.get(&champion.id).is_none_or(OrderedMap::is_empty)).collect::<Vec<_>>() {
        let mut own = OrderedMap::new();
        for lane in lanes_of(champion) {
            let like: Vec<_> = like(sides, lanes, &champion.id, &lane).into_iter().take(CHAMPIONS_ALIKE).collect();
            let Some((_, first)) = like.first() else { continue };
            let all: Vec<&LaneStart> = like.iter().map(|(_, start)| *start).collect();
            let start = LaneStart {
                skills: USUAL_SKILLS.into(),
                boots: mean(&all, |start| &start.boots),
                first: mean(&all, |start| &start.first),
                later: mean(&all, |start| &start.later),
                ..(*first).clone()
            };
            let names: Vec<&str> = like.iter().map(|(id, _)| id.as_str()).collect();
            news.push(format!("new champion {} {lane}: starts from the lists of {}", champion.id, names.join(", ")));
            own.insert(lane, start);
        }
        lanes.insert(champion.id.clone(), own);
    }
}

/// What names something the game took away is as the most alike champion has it.
fn mend(sides: &BTreeMap<String, Sides>, lanes: &mut Lanes, news: &mut Vec<String>) {
    let whole = |start: &LaneStart| [&start.runes, &start.shards, &start.spells].map(|part| !part.is_empty());
    let is_broken = |start: &LaneStart| whole(start).contains(&false) || start.start == 0;
    let broken = lanes.iter().flat_map(|(id, own)| own.iter().filter(|(_, start)| is_broken(start)).map(move |(lane, _)| (id.clone(), lane.clone())));
    for (id, lane) in broken.collect::<Vec<_>>() {
        let like: Vec<LaneStart> = like(sides, lanes, &id, &lane).into_iter().map(|(_, start)| start.clone()).collect();
        let Some(start) = lanes.get_mut(&id).and_then(|own| own.get_mut(&lane)) else { continue };
        for (own, of) in [
            (&mut start.runes, (|start| &start.runes) as fn(&LaneStart) -> &Vec<u32>),
            (&mut start.shards, |start| &start.shards),
            (&mut start.spells, |start| &start.spells),
        ] {
            if own.is_empty() {
                *own = like.iter().map(of).find(|theirs| !theirs.is_empty()).cloned().unwrap_or_default();
            }
        }
        if start.start == 0 {
            start.start = like.iter().map(|start| start.start).find(|id| *id != 0).unwrap_or_default();
        }
        news.push(format!("{id} {lane}: a rune, a spell or the starting item is gone from the game"));
    }
}

pub fn made(kept: &Kept, records: &Records) -> Made {
    let mut names = Names::new(records);
    let mut news = Vec::new();
    let mut lanes = Lanes::new();
    for champion in records.champions {
        let own = kept.champions.get(&champion.id).map(|kept| &kept.lanes);
        let own = own.into_iter().flatten().map(|(lane, kept)| (lane.clone(), names.start(kept)));
        lanes.insert(champion.id.clone(), own.collect());
    }
    let gone = names.gone();
    if !gone.is_empty() {
        news.push(format!("gone from the game: {}", told(&gone)));
    }
    let sides: BTreeMap<String, Sides> = records.champions.iter().map(|champion| (champion.id.clone(), champion_sides(champion))).collect();
    mend(&sides, &mut lanes, &mut news);
    enter_champions(records.champions, &sides, &mut lanes, &mut news);
    enter_items(kept, records.items, &mut lanes, &mut news);
    Made { lanes, news }
}
