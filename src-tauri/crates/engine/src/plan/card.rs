//! The numbers of a "?" card. Enemies, fights and effects are what `coach` tells of an item. The
//! rest of the match it does not split, so the item is weighed again in the same match without it:
//! what that changes is what it counts for.

use coach::{why_all, Effort, Why};

use super::answer::pending;
use super::book::Book;
use super::question::{ItemQuestion, ItemSeat};
use super::steps::found;
use super::words::{because, second};
use crate::screens::{FactorKind, WhyCard, WhyFactor, WhyPart, WhyRequest};
use crate::Db;

fn seats(all: &[ItemSeat], change: impl Fn(&ItemSeat) -> ItemSeat) -> Vec<ItemSeat> {
    all.iter().map(change).collect()
}

/// The same match without what a factor is about. None when nothing of it is known.
fn without(question: &ItemQuestion, kind: FactorKind) -> Option<ItemQuestion> {
    let ItemQuestion { allies, enemies, gold, .. } = question;
    // A recommendation of before would be taken up again, whatever is asked.
    let same = ItemQuestion { previous: None, ..question.clone() };
    match kind {
        FactorKind::Enemy => None,
        FactorKind::Allies => allies.iter().any(|seat| seat.champion.is_some()).then(|| {
            let nobody = |seat: &ItemSeat| ItemSeat { role: seat.role.clone(), ..ItemSeat::default() };
            ItemQuestion { allies: seats(allies, nobody), ..same }
        }),
        FactorKind::Gold => gold.filter(|&gold| gold > 0.0).map(|_| ItemQuestion { gold: Some(0.0), ..same }),
        FactorKind::Lead => enemies.iter().any(|seat| seat.items.is_some()).then(|| {
            let ordinary = |seat: &ItemSeat| ItemSeat { items: None, level: None, ..seat.clone() };
            ItemQuestion { allies: seats(allies, ordinary), enemies: seats(enemies, ordinary), ..same }
        }),
    }
}

const REST: [FactorKind; 3] = [FactorKind::Allies, FactorKind::Gold, FactorKind::Lead];

fn total(all: &[Why]) -> f64 {
    all.iter().map(|why| why.gain).sum()
}

struct Asked<'a> {
    book: &'a Book,
    order: Vec<u32>,
    items: Vec<u32>,
}

impl Asked<'_> {
    // None when it was called off.
    fn weigh(&self, question: &ItemQuestion, effort: &Effort) -> Option<Vec<Why>> {
        let known = question.known(self.book);
        let all = why_all(&self.book.sheets, &self.book.typical, &known, &self.order, &self.items, effort);
        found(all).map(Option::unwrap_or_default)
    }
}

fn asked<'a>(db: &Db, book: &'a Book, request: &WhyRequest) -> Asked<'a> {
    let order = pending(db, &request.question, &request.order);
    let items = request.item.map_or_else(|| order.clone(), |id| vec![id]);
    Asked { book, order, items }
}

// The stats and the effects of an item, or the items of a build.
fn parts(book: &Book, items: &[u32], alone: bool, all: &[Why], gain: f64) -> Vec<WhyPart> {
    let share = |value: f64| if gain > 0.0 { (value / gain).clamp(0.0, 1.0) } else { 0.0 };
    let none = WhyPart { item: None, effect: None, place: None, weight: 0.0 };
    if !alone {
        let of = |id: &u32| all.iter().find(|why| why.item == *id).map_or(0.0, |why| why.gain);
        return items.iter().map(|id| WhyPart { item: Some(*id), weight: share(of(id)), ..none.clone() }).collect();
    }
    let why = all.first();
    let sheet = items.first().and_then(|id| book.sheets.items().find(|sheet| sheet.id == *id));
    let mut names: Vec<&str> = Vec::new();
    for piece in sheet.iter().flat_map(|sheet| &sheet.pieces) {
        if !names.contains(&piece.name.as_str()) {
            names.push(&piece.name);
        }
    }
    let lost = |name: &str| why.and_then(|why| why.effects.iter().find(|(effect, _)| effect == name)).map_or(0.0, |(_, lost)| *lost);
    let effects = names.into_iter().map(|name| WhyPart {
        place: sheet.and_then(|sheet| book.place_of(sheet.id, name)),
        effect: Some(name.to_string()),
        weight: share(lost(name)),
        ..none.clone()
    });
    std::iter::once(WhyPart { weight: share(why.map_or(0.0, |why| why.stats)), ..none.clone() }).chain(effects).collect()
}

/// `all`: what is known of the items asked about, nothing yet when empty. `rest`: how much what
/// they give changes without each other factor there is something to know of.
fn drawn(db: &Db, book: &Book, request: &WhyRequest, items: &[u32], all: &[Why], rest: &[(FactorKind, f64)]) -> WhyCard {
    let gain = total(all);
    let share = |value: f64| if gain > 0.0 { (value / gain).clamp(0.0, 1.0) } else { 0.0 };
    let known = request.question.enemies.iter().filter_map(|seat| seat.champion.clone());
    let enemies = known.filter(|id| db.champion(id).is_some()).map(|id| {
        let lost = all.iter().flat_map(|why| &why.enemies).filter(|(enemy, _)| *enemy == id).map(|(_, lost)| lost).sum();
        WhyFactor { kind: FactorKind::Enemy, weight: share(lost), champion: Some(id) }
    });
    let others = REST.into_iter().filter(|&kind| without(&request.question, kind).is_some()).map(|kind| {
        let weight = rest.iter().find(|(other, _)| *other == kind).map_or(0.0, |(_, weight)| *weight);
        WhyFactor { kind, champion: None, weight }
    });
    let card = WhyCard {
        known: gain > 0.0,
        factors: enemies.chain(others).collect(),
        fights: std::array::from_fn(|scene| share(all.iter().map(|why| why.scenes[scene]).sum())),
        parts: parts(book, items, request.item.is_some(), all, gain),
        because: Vec::new(),
        second: request.item.and(all.first()).and_then(second),
    };
    let because = if card.known { because(db, book, request, &card) } else { Vec::new() };
    WhyCard { because, ..card }
}

/// The card with what the recommendation already found out of its items, which may be nothing.
pub fn card(db: &Db, book: &Book, request: &WhyRequest, known: &[Why]) -> WhyCard {
    let asked = asked(db, book, request);
    let known: Vec<Why> = known.iter().filter(|why| asked.items.contains(&why.item)).cloned().collect();
    drawn(db, book, request, &asked.items, &known, &[])
}

/// The whole card. None when it was called off.
pub fn whole_card(db: &Db, book: &Book, request: &WhyRequest, effort: &Effort) -> Option<WhyCard> {
    let asked = asked(db, book, request);
    let question = ItemQuestion { previous: None, ..request.question.clone() };
    let all = asked.weigh(&question, effort)?;
    let mut rest = Vec::new();
    for kind in REST {
        let Some(less) = without(&question, kind) else { continue };
        // An item the match would never get to that way says nothing of what it is worth in it.
        let less = asked.weigh(&less, effort)?;
        let both: Vec<Why> = all.iter().filter(|why| less.iter().any(|other| other.item == why.item)).cloned().collect();
        let (before, after) = (total(&both), total(&less));
        rest.push((kind, if before > 0.0 { ((after - before) / before).abs().min(1.0) } else { 0.0 }));
    }
    Some(drawn(db, book, request, &asked.items, &all, &rest))
}
