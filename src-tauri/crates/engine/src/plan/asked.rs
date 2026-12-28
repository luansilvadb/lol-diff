//! The question behind each screen's request.

use super::memory::{MatchMemory, Side};
use super::question::{ItemQuestion, ItemSeat, SeenItem};
use super::shelf::{held, waits_for_boots};
use crate::screens::{ChampionRequest, DraftFocusRequest, MatchMe, MatchRequest};
use crate::{Db, JsMap};

const RUNES: usize = 6;
const LEVELS: std::ops::RangeInclusive<f64> = 1.0..=20.0;
// Past it a walk back to base is no longer the same one.
const IN_BASE_MINUTES: f64 = 0.25;

fn named(text: &Option<String>) -> Option<String> {
    text.clone().filter(|text| !text.is_empty())
}

fn champion(id: impl Into<String>, role: Option<&str>) -> ItemSeat {
    ItemSeat { champion: Some(id.into()), role: role.map(str::to_string), ..ItemSeat::default() }
}

/// The champion page: a lane opponent and, from a match or a draft, the rest of that team.
pub fn lane_question(db: &Db, request: &ChampionRequest) -> ItemQuestion {
    let positions = db.champion(&request.champion_id).map(|champion| champion.positions.as_slice());
    let role = named(&request.role).or_else(|| positions?.first().cloned());
    let laner = named(&request.enemy_id).filter(|id| db.champion(id).is_some());
    let others = request.enemy_ids.iter().filter(|id| !id.is_empty() && Some(*id) != laner.as_ref());
    let enemies = laner.iter().map(|id| champion(id, role.as_deref())).chain(others.map(|id| champion(id, None)));
    let me = champion(&request.champion_id, role.as_deref());
    ItemQuestion { enemies: enemies.collect(), me, ..ItemQuestion::default() }
}

/// The champion in focus with the draft around it. A champion only hovered is nobody's yet.
pub fn draft_question(db: &Db, request: &DraftFocusRequest) -> Option<ItemQuestion> {
    let draft = &request.draft;
    let focus = named(&request.focus)?;
    let opponent = draft.opponent(db);
    let mine = named(&Some(draft.my_role.clone()));
    let allies = draft.allies.iter().filter(|seat| !seat.is_me && !seat.hovering);
    let allies = allies.filter_map(|seat| Some(champion(named(&seat.champion_id)?, named(&seat.role).as_deref())));
    let enemies = draft.enemies.iter().filter(|seat| !seat.hovering).filter_map(|seat| {
        let id = named(&seat.champion_id)?;
        let role = named(&seat.role);
        // Whoever was marked as the lane opponent takes the lane from the one guessed into it.
        let role = match opponent.as_ref() {
            Some(marked) if *marked == id => mine.clone(),
            Some(_) => role.filter(|role| Some(role) != mine.as_ref()),
            None => role,
        };
        Some(champion(id, role.as_deref()))
    });
    Some(ItemQuestion {
        me: champion(focus, mine.as_deref()),
        allies: allies.collect(),
        enemies: enemies.collect(),
        ..ItemQuestion::default()
    })
}

fn number(value: Option<f64>) -> Option<u32> {
    value.filter(|&value| value >= 1.0).map(|value| value as u32)
}

fn pair(spells: &[Option<f64>]) -> Option<Vec<u32>> {
    let known: Vec<u32> = spells.iter().filter_map(|&id| number(id)).collect();
    (known.len() == 2).then_some(known)
}

fn level(value: f64) -> Option<u8> {
    LEVELS.contains(&value).then_some(value as u8)
}

fn ranks(abilities: Option<&JsMap<Option<f64>>>) -> Option<[u8; 4]> {
    let abilities = abilities.filter(|abilities| !abilities.is_empty())?;
    let rank = |key: &str| abilities.get(key).copied().flatten().unwrap_or(0.0).clamp(0.0, 6.0) as u8;
    Some(["Q", "W", "E", "R"].map(rank))
}

fn my_seat(me: &MatchMe, role: Option<&str>, items: Vec<SeenItem>) -> ItemSeat {
    let page: Vec<u32> = me.runes.iter().filter_map(|&id| number(id)).collect();
    // The page is the six runes and then the three shards.
    let whole = page.len() > RUNES;
    ItemSeat {
        champion: named(&me.champion_id),
        role: role.map(str::to_string),
        level: level(me.level),
        items: Some(items),
        keystone: if whole { None } else { number(me.keystone) },
        runes: whole.then(|| page[..RUNES].to_vec()),
        shards: whole.then(|| page[RUNES..].to_vec()),
        spells: pair(&me.spells),
        ranks: ranks(me.abilities.as_ref()),
        skills: None,
        takedowns: None,
    }
}

fn takedowns(me: &MatchMe) -> Option<u32> {
    me.takedowns.map(|takedowns| takedowns.max(0.0) as u32)
}

/// Whether the game sells the player of a running match no boots yet.
pub(crate) fn boots_wait(db: &Db, request: &MatchRequest) -> bool {
    let me = &request.me;
    db.book().is_some_and(|book| {
        let items = held(db, book, &me.items, me.hidden_boots.as_ref(), None).into_iter();
        let seat = my_seat(me, None, items.map(|id| SeenItem { id, since: None }).collect());
        waits_for_boots(db, book, &ItemSeat { takedowns: takedowns(me), ..seat }, request.minute)
    })
}

/// A running match, with what `memory` has followed of it.
pub fn match_question(db: &Db, request: &MatchRequest, memory: &MatchMemory) -> ItemQuestion {
    let MatchRequest { me, allies, enemies, minute, .. } = request;
    let role = request.my_role(db);
    let last_purchase = memory.last_purchase();
    let allies = allies.iter().filter(|ally| ally.name != me.name).map(|ally| ItemSeat {
        champion: named(&ally.champion_id),
        role: named(&ally.position),
        level: ally.level.and_then(level),
        items: Some(memory.items(Side::Ally, &ally.champion_id)),
        keystone: number(ally.keystone),
        spells: pair(&ally.spells),
        ..ItemSeat::default()
    });
    let enemies = enemies.iter().map(|enemy| ItemSeat {
        champion: named(&enemy.champion_id),
        role: named(&enemy.position),
        level: enemy.level.and_then(level),
        items: Some(memory.items(Side::Enemy, &enemy.champion_id)),
        keystone: number(enemy.keystone),
        spells: pair(&enemy.spells),
        ..ItemSeat::default()
    });
    let mut seat = my_seat(me, role.as_deref(), memory.items(Side::Me, &me.champion_id));
    // Told only while it matters: with every other kill the same question would be another one.
    if db.book().is_some_and(|book| waits_for_boots(db, book, &seat, *minute)) {
        seat.takedowns = takedowns(me);
    }
    let mut question = ItemQuestion {
        minute: *minute,
        allies: allies.collect(),
        enemies: enemies.collect(),
        me: seat,
        gold: Some(request.build_gold),
        towers_down: request.towers_down.map(|towers| towers.max(0.0) as u32),
        in_base: me.dead || last_purchase.is_some_and(|at| (0.0..IN_BASE_MINUTES).contains(&(minute - at))),
        last_purchase,
        previous: None,
    }
    .ordered();
    question.previous = memory.before(&question).and_then(|plan| plan.previous.clone());
    question
}
