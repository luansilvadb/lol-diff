//! The numbers of a "?" card. Enemies, fights and effects are what `coach` tells of an item. The
//! rest of the match it does not split, so the item is weighed again in the same match without it:
//! what that changes is what it counts for.

use advisor::paired;
use coach::{gains, is_long, why_all, Effort, Gain, Why};

use super::answer::pending;
use super::book::Book;
use super::parts::{effects_of, items_of, shares, summed, total};
use super::question::{ItemQuestion, ItemSeat};
use super::steps::found;
use super::words::{because, second};
use crate::screens::{FactorKind, WhyCard, WhyFactor, WhyRequest};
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

    fn gains(&self, question: &ItemQuestion, effort: &Effort) -> Option<Vec<Gain>> {
        let known = question.known(self.book);
        let all = gains(&self.book.sheets, &self.book.typical, &known, &self.order, &self.items, effort);
        found(all).map(Option::unwrap_or_default)
    }
}

fn asked<'a>(db: &Db, book: &'a Book, request: &WhyRequest) -> Asked<'a> {
    let order = pending(db, &request.question, &request.order);
    let items = request.item.map_or_else(|| order.clone(), |id| vec![id]);
    Asked { book, order, items }
}

/// `all`: what is known of the items asked about, nothing yet when empty. `rest`: how much what
/// they give changes without each other factor there is something to know of.
fn drawn(db: &Db, book: &Book, request: &WhyRequest, items: &[u32], all: &[Why], rest: &[WhyFactor]) -> WhyCard {
    let gain = total(all);
    let share = shares(gain);
    let known = request.question.enemies.iter().filter_map(|seat| seat.champion.clone());
    let enemies = known.filter(|id| db.champion(id).is_some()).map(|id| {
        let lost = all.iter().flat_map(|why| &why.by_scene.enemies).filter(|(enemy, _)| *enemy == id);
        let lost = summed(lost.map(|(_, lost)| *lost));
        WhyFactor { kind: FactorKind::Enemy, champion: Some(id), weight: share(lost.iter().sum()), fights: lost.map(&share) }
    });
    let others = REST.into_iter().filter(|&kind| without(&request.question, kind).is_some()).map(|kind| {
        let found = rest.iter().find(|other| other.kind == kind).cloned();
        found.unwrap_or(WhyFactor { kind, champion: None, weight: 0.0, fights: [0.0; 3] })
    });
    let card = WhyCard {
        known: gain > 0.0,
        long: request.item.is_some() && all.iter().any(|why| why.long),
        factors: enemies.chain(others).collect(),
        fights: summed(all.iter().map(|why| why.scenes)).map(&share),
        parts: request.item.map_or_else(|| items_of(items, all), |id| effects_of(book, id, all.first())),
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
    let mut card = drawn(db, book, request, &asked.items, &known, &[]);
    // Said at once, or the card would change its words under the reader once the fights are in.
    // The recommendation knows it, unless nothing of the item was worked out yet.
    let unknown = |item: &u32| asked.order.contains(item) && !known.iter().any(|why| why.item == *item);
    if let Some(item) = request.item.filter(unknown) {
        let question = ItemQuestion { previous: None, ..request.question.clone() };
        card.long = is_long(&book.sheets, &book.typical, &question.known(book), &asked.order, item);
    }
    card
}

/// The whole card. None when it was called off.
pub fn whole_card(db: &Db, book: &Book, request: &WhyRequest, effort: &Effort) -> Option<WhyCard> {
    let asked = asked(db, book, request);
    let question = ItemQuestion { previous: None, ..request.question.clone() };
    // The card of a whole build tells of what an ordinary match gets to.
    let effort = &Effort { ordinary: request.item.is_none(), ..effort.clone() };
    let all = asked.weigh(&question, effort)?;
    let mut rest = Vec::new();
    for kind in REST {
        let Some(less) = without(&question, kind) else { continue };
        // An item the match would never get to that way says nothing of what it is worth in it.
        let less = asked.gains(&less, effort)?;
        let both = || all.iter().filter(|why| less.iter().any(|other| other.item == why.item));
        let (before, after) = (both().map(|why| why.gain).sum(), less.iter().map(|other| other.gain).sum());
        let share = shares(before);
        let change = |before: f64, after: f64| share((after - before).abs());
        let fights = paired(summed(both().map(|why| why.scenes)), summed(less.iter().map(|other| other.scenes)), change);
        rest.push(WhyFactor { kind, champion: None, weight: change(before, after), fights });
    }
    Some(drawn(db, book, request, &asked.items, &all, &rest))
}
