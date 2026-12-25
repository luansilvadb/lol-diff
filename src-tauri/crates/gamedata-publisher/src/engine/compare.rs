//! How much of the usual builds a candidate changes against the published database. Many builds are
//! about as good as each other, and working them out again picks another of them: what counts is
//! whether the published one is still worth buying with the numbers of the candidate.

use std::collections::BTreeSet;

use ::engine::plan::{effort, Book, ItemQuestion, ItemSeat};
use ::engine::Db;

use super::across::across;
use super::guarded;
use crate::limits::MIN_WORTH_KEPT;

/// Early, when the first items are what a build is about.
const MINUTE: f64 = 6.0;
/// The items a build is known by.
const MAIN: usize = 3;

#[derive(Default)]
pub(super) struct Compared {
    pub compared: u32,
    pub same: u32,
    pub changed: BTreeSet<String>,
}

type Usual<'a> = (&'a str, &'a str, &'a [u32]);

// The build of every position a champion is listed in. Without a table (the first ones published had
// none) there is nothing to compare with.
fn usual(db: &Db) -> Vec<Usual<'_>> {
    let Some(book) = db.book() else { return Vec::new() };
    let of = |id: &str, role: &str| Some(book.usual(id, Some(role))?.order.as_slice());
    let positions = db.champions().iter().flat_map(|c| c.positions.iter().map(move |role| (c.id.as_str(), role.as_str())));
    positions.filter_map(|(id, role)| Some((id, role, of(id, role)?))).collect()
}

fn main_items(db: &Db, order: &[u32]) -> Vec<u32> {
    let boots = |id: u32| db.item(id).is_some_and(|item| item.category.starts_with("boots"));
    let mut main: Vec<u32> = order.iter().copied().filter(|&id| !boots(id)).take(MAIN).collect();
    main.sort_unstable();
    main
}

fn still_good(db: &Db, book: &Book, (champion, role, was): &Usual) -> bool {
    // A position lost is a build that is gone.
    let listed = db.champion(champion).is_some_and(|c| c.positions.iter().any(|position| position == role));
    let Some(now) = book.usual(champion, Some(role)).filter(|_| listed) else { return false };
    if main_items(db, was) == main_items(db, &now.order) {
        return true;
    }
    if was.iter().any(|&id| db.item(id).is_none()) {
        return false;
    }
    let me = ItemSeat { champion: Some(champion.to_string()), role: Some(role.to_string()), ..ItemSeat::default() };
    let question = ItemQuestion { minute: MINUTE, me, ..ItemQuestion::default() };
    let orders = [was.to_vec(), now.order.clone()];
    let weighed = guarded(|| book.weigh(&question, &effort(1), &orders).ok_or("nothing to weigh"));
    matches!(weighed.as_deref(), Ok([was, now]) if *was >= MIN_WORTH_KEPT * now)
}

pub(super) fn compare(db: &Db, before: &Db) -> Compared {
    let published = usual(before);
    let Some(book) = db.book() else { return Compared::default() };
    let kept = across(&published, |build| still_good(db, book, build));
    let mut all = Compared { compared: published.len() as u32, ..Compared::default() };
    for ((champion, ..), kept) in published.iter().zip(kept) {
        if kept {
            all.same += 1;
        } else {
            all.changed.insert(champion.to_string());
        }
    }
    all
}
