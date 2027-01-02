//! The match behind what each screen asks.

use super::champion_page::ChampionRequest;
use super::draft::DraftFocusRequest;
use super::match_request::MatchRequest;
use crate::builds::{Match, Seat};
use crate::db::whole;
use crate::live::is_finished_boots;
use crate::{Db, Field, HiddenBoots, ItemIds};

/// Magical Footwear brings the first boots at this minute, a little sooner for each takedown, and
/// keeps its owner from buying any until then.
const MAGICAL_FOOTWEAR: u32 = 8304;
const FREE_BOOTS: f64 = 12.0;
const SOONER: f64 = 0.75;
/// The clock that is read runs a little behind the inventory, or ahead of it.
const LATE: f64 = 0.25;
const PLAIN_BOOTS: [u32; 2] = [1001, 2422];

fn named(text: Option<&String>) -> Option<String> {
    text.filter(|text| !text.is_empty()).cloned()
}

fn seat(champion: &str, lane: Option<String>) -> Seat {
    Seat { champion: champion.to_string(), lane, items: Vec::new() }
}

fn items(ids: &ItemIds) -> Vec<u32> {
    ids.iter().filter_map(|id| whole(*id)).collect()
}

/// The lane asked for, or the one the champion is played in most.
fn lane_of(db: &Db, champion: &str, lane: Option<&String>) -> Option<String> {
    named(lane).or_else(|| db.champion(champion)?.positions.first().cloned())
}

/// The champion page: a lane opponent and, from a match or a draft, the rest of that team.
pub(super) fn lane_match(db: &Db, request: &ChampionRequest) -> Match {
    let lane = lane_of(db, &request.champion_id, request.role.as_ref());
    let rival = named(request.enemy_id.as_ref()).filter(|id| db.champion(id).is_some());
    let others = request.enemy_ids.iter().filter(|id| !id.is_empty() && Some(*id) != rival.as_ref());
    let enemies = rival.iter().map(|id| seat(id, lane.clone())).chain(others.map(|id| seat(id, None)));
    Match { enemies: enemies.collect(), me: seat(&request.champion_id, lane), ..Match::default() }
}

/// The champion in focus with the draft around it. A champion only hovered is nobody's yet.
pub(super) fn draft_match(db: &Db, request: &DraftFocusRequest, focus: &str) -> Match {
    let draft = &request.draft;
    let facing = draft.opponent(db);
    let mine = named(Some(&draft.my_role));
    let enemies = draft.enemies.iter().filter(|enemy| !enemy.hovering).filter_map(|enemy| {
        let id = named(enemy.champion_id.as_ref())?;
        let lane = named(enemy.role.as_ref());
        // Whoever was marked as the lane opponent takes the lane from the one guessed into it.
        let lane = match &facing {
            Some(facing) if *facing == id => mine.clone(),
            Some(_) => lane.filter(|lane| Some(lane) != mine.as_ref()),
            None => lane,
        };
        Some(seat(&id, lane))
    });
    Match { me: seat(focus, mine.clone()), enemies: enemies.collect(), ..Match::default() }
}

/// What a player holds, with the boots in the slot the game does not list.
fn bag(db: &Db, request: &MatchRequest) -> Vec<u32> {
    let me = &request.me;
    let hidden = me.hidden_boots.as_ref();
    let seen = hidden.and_then(|hidden| whole(hidden.id.value().copied()));
    // Finished boots that nobody saw are taken for the usual ones.
    let unseen = |_: &HiddenBoots| {
        let champion = me.champion_id.as_deref()?;
        db.start(champion, request.my_role(db).as_deref())?.boots.first().map(|(id, _)| *id)
    };
    let finished = hidden.filter(|hidden| hidden.finished == Field::Value(true));
    items(&me.items).into_iter().chain(seen.or_else(|| finished.and_then(unseen))).collect()
}

fn boots_wait(db: &Db, request: &MatchRequest, bag: &[u32]) -> bool {
    let me = &request.me;
    let brought = me.runes.iter().any(|rune| whole(*rune) == Some(MAGICAL_FOOTWEAR));
    let shod = bag.iter().any(|id| PLAIN_BOOTS.contains(id) || is_finished_boots(db, f64::from(*id)));
    let due = (FREE_BOOTS - SOONER * me.takedowns.unwrap_or(0.0)).max(0.0);
    brought && !shod && request.minute < due + LATE
}

/// A running match. `rival`: the lane opponent, by its place among the enemies.
pub(super) fn running_match(db: &Db, request: &MatchRequest, rival: Option<usize>) -> Match {
    let lane = request.my_role(db);
    let enemies = request.enemies.iter().enumerate().filter_map(|(at, enemy)| {
        let own = named(enemy.position.as_ref()).filter(|own| Some(own) != lane.as_ref());
        let lane = if Some(at) == rival { lane.clone() } else { own };
        Some(Seat { champion: named(enemy.champion_id.as_ref())?, lane, items: items(&enemy.items) })
    });
    let allies = request.allies.iter().filter(|ally| ally.name != request.me.name).filter_map(|ally| {
        let lane = named(ally.position.as_ref());
        Some(Seat { champion: named(ally.champion_id.as_ref())?, lane, items: items(&ally.items) })
    });
    let bag = bag(db, request);
    Match {
        enemies: enemies.collect(),
        allies: allies.collect(),
        boots_wait: boots_wait(db, request, &bag),
        me: Seat { champion: request.me.champion_id.clone().unwrap_or_default(), lane: lane.clone(), items: bag },
    }
}
