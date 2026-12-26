//! The words of a "?" card: why, in the two things that weigh most, and the item that came second.

use coach::Why;
use gamedata::DamageType;

use super::book::Book;
use super::question::ItemSeat;
use super::reasons::holds;
use super::shelf::is_finished;
use crate::attributes::{ChampionNumbers, ItemNumbers};
use crate::js::or_zero;
use crate::live::stat_at;
use crate::screens::{FactorKind, WhyCard, WhyFactor, WhyRequest, WhySecond};
use crate::{Db, TextKey};

/// Something of the match that weighs less than this is not why.
const COUNTS: f64 = 0.08;
/// A second enemy is named when it weighs this much of what the first does.
const BESIDE: f64 = 0.6;
/// Somebody with this many times the health of ordinary people has a lot of it.
const TOUGH: f64 = 1.15;
/// Health is compared at this level and with this many items.
const LEVEL: f64 = 11.0;
const ITEMS: usize = 3;
/// How far behind the second is, as a share of what the item gives.
const NEARLY: f64 = 0.04;
const CLOSE: f64 = 0.15;
/// By `WhyCard::fights`.
const FIGHTS: [&str; 3] = ["why.because.lane", "why.because.encounter", "why.because.team"];

fn health(db: &Db, book: &Book, seat: &ItemSeat) -> Option<f64> {
    let id = seat.champion.as_deref()?;
    let champion = db.champion(id)?;
    let held: Vec<u32> = seat.items.iter().flatten().map(|item| item.id).filter(|&id| is_finished(db, id)).collect();
    let usual = book.usual(id, seat.role.as_deref()).map(|build| build.order.iter().take(ITEMS).copied().collect());
    let items = if held.len() >= ITEMS { held } else { usual.unwrap_or(held) };
    let given = items.iter().filter_map(|&id| db.item(id)).map(|item| or_zero(item.stat("hp"))).sum::<f64>();
    Some(stat_at(champion.base_stat("hp"), champion.base_stat("hpperlevel"), LEVEL) + given)
}

/// The health of whoever stands for each lane, which is everybody's in little.
fn ordinary(db: &Db, book: &Book) -> f64 {
    let cast = book.typical.cast.iter().flat_map(|(lane, all)| all.iter().map(move |extra| (lane, extra)));
    let all: Vec<f64> = cast
        .filter_map(|(lane, extra)| {
            let (champion, role) = (Some(extra.champion.clone()), Some(lane.to_string()));
            health(db, book, &ItemSeat { champion, role, ..ItemSeat::default() })
        })
        .collect();
    all.iter().sum::<f64>() / all.len().max(1) as f64
}

/// What the enemies that weigh most have in common.
fn enemies(db: &Db, book: &Book, request: &WhyRequest, named: &[&str]) -> TextKey {
    let seats: Vec<&ItemSeat> = named
        .iter()
        .filter_map(|id| request.question.enemies.iter().find(|seat| seat.champion.as_deref() == Some(*id)))
        .collect();
    let usual = ordinary(db, book);
    let tough = |seat: &&ItemSeat| health(db, book, seat).is_some_and(|health| health >= TOUGH * usual);
    let deals = |kind: DamageType| named.iter().all(|id| db.champion(id).is_some_and(|champion| champion.damage_type == kind));
    let what = if request.item.is_some_and(|id| holds(db, id)) {
        match () {
            () if deals(DamageType::Ad) => "physical",
            () if deals(DamageType::Ap) => "magic",
            () => "hold",
        }
    } else if !seats.is_empty() && seats.iter().all(tough) {
        "tough"
    } else {
        "against"
    };
    match named {
        [one, other, ..] => TextKey::with(format!("why.because.{what}Two"), [("champ", (*one).into()), ("enemy", (*other).into())]),
        _ => TextKey::with(format!("why.because.{what}"), [("enemy", named.first().copied().unwrap_or_default().into())]),
    }
}

fn of_match(db: &Db, book: &Book, request: &WhyRequest, card: &WhyCard) -> Option<TextKey> {
    let mut factors: Vec<&WhyFactor> = card.factors.iter().filter(|factor| factor.weight >= COUNTS).collect();
    factors.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    let first = *factors.first()?;
    Some(match first.kind {
        FactorKind::Allies => TextKey::new("why.because.allies"),
        FactorKind::Gold => TextKey::new("why.because.gold"),
        FactorKind::Lead => TextKey::new("why.because.lead"),
        FactorKind::Enemy => {
            let beside = factors.iter().filter(|factor| factor.weight >= BESIDE * first.weight);
            let named: Vec<&str> = beside.filter_map(|factor| factor.champion.as_deref()).take(2).collect();
            enemies(db, book, request, &named)
        }
    })
}

// Of an item, its stats or an effect; of a build, nothing: its items are there to be seen.
fn of_item(request: &WhyRequest, card: &WhyCard) -> Option<TextKey> {
    let item = f64::from(request.item?);
    let part = card.parts.iter().max_by(|a, b| a.weight.total_cmp(&b.weight))?;
    Some(match (&part.effect, part.place) {
        (Some(_), Some(place)) => TextKey::with("why.because.effect", [("effect", item.into()), ("place", (place as f64).into())]),
        (Some(_), None) => TextKey::new("why.because.anEffect"),
        (None, _) => TextKey::new("why.because.stats"),
    })
}

/// What of the match weighs most, and the fights the item does most in.
pub(super) fn because(db: &Db, book: &Book, request: &WhyRequest, card: &WhyCard) -> Vec<TextKey> {
    let fights = FIGHTS.into_iter().zip(card.fights);
    let fight = fights.max_by(|(_, one), (_, other)| one.total_cmp(other)).map(|(key, _)| TextKey::new(key));
    match of_match(db, book, request, card) {
        Some(first) => [Some(first), fight].into_iter().flatten().collect(),
        None => [fight, of_item(request, card)].into_iter().flatten().collect(),
    }
}

pub(super) fn second(why: &Why) -> Option<WhySecond> {
    let (id, behind) = why.second.filter(|_| why.gain > 0.0)?;
    let share = behind / why.gain;
    let key = match () {
        // The order was chosen for the whole match, and this is a look at one minute of it.
        () if share < -NEARLY => "why.second.then",
        () if share <= NEARLY => "why.second.nearly",
        () if share <= CLOSE => "why.second.close",
        () => "why.second.behind",
    };
    Some(WhySecond { id, key: key.to_string() })
}
