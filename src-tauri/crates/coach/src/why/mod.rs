//! What an item of a recommendation is there for: in which fights it works, against whom, by its
//! numbers or by which of its effects, and what would take its place.
//!
//! Everything is told at one moment, a little after the item is ready, with what I will be holding
//! then: it is the item's own value and not the path's, and cheap enough for a card on the screen.

mod instead;
mod parts;

use advisor::{follow, scene_weights, Held, SECONDS_PER_SPEED};
use fighters::Sheets;

use crate::advise::opening;
use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::typical::Typical;
use instead::{second, Place};
use parts::{Parts, Without};

/// Minutes after it is ready at which an item is looked at: about halfway to the next one.
const SETTLED: f64 = 5.0;

/// Why an item is worth buying. Everything is in seconds of fighting a minute, the unit of
/// `Answer::gain`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Why {
    pub item: u32,
    /// The minute it is told at.
    pub minute: f64,
    /// What the item gives, over an empty place.
    pub gain: f64,
    /// That gain in lane trades, encounters and team fights.
    pub scenes: [f64; 3],
    /// And in getting around faster between them.
    pub walking: f64,
    /// By known enemy, how much of the gain goes away if that one is not in the fights, most
    /// first. Below 0, the item is worth more without them.
    pub enemies: Vec<(String, f64)>,
    /// What the item gives by its numbers alone, with none of its effects.
    pub stats: f64,
    /// By effect, how much of the gain goes away without it, most first. They need not add up:
    /// two effects may do the same work, or one may need the other.
    pub effects: Vec<(String, f64)>,
    /// The best other item to have in its place at that minute, and how far behind it is, price
    /// counted. Below 0 it is ahead: the order chose this one for the whole match, and by then the
    /// other would do as well or better.
    pub second: Option<(u32, f64)>,
    /// Fights run.
    pub calls: usize,
}

/// `id`, or what it has turned into by then.
fn grown(book: &Book, held: &Held, id: u32) -> Option<u32> {
    if held.has(id) {
        return Some(id);
    }
    let sheet = book.items.iter().find(|sheet| sheet.id == id)?;
    let next = sheet.growth.iter().find_map(|growth| growth.becomes)?;
    held.has(next).then_some(next)
}

/// Why `item` is in `order`, the order of an answer to the same match. `None` when it is not, when
/// the match is not expected to get to it, or when no sheet describes my champion.
pub fn why(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    order: &[u32],
    item: u32,
    effort: &Effort,
) -> Option<Why> {
    let book = Book::new(sheets, typical);
    let asked = opening(&book, known, effort.simulator(), effort.lineups)?;
    let (judge, request) = (&asked.judge, &asked.request);
    let path = follow(&book.catalog, request, &effort.planner, order);
    let &(_, ready) = path.completions().iter().find(|(done, _)| *done == item)?;
    let minute = ready + SETTLED;
    let held = path.held_at(&book.catalog, minute);
    let id = grown(&book, &held, item)?;
    let others = held.items().iter().copied().filter(|other| other.id != id);
    let without = Without {
        id,
        held: Held::new(others.collect()),
    };
    let now = request.player.minute;
    let weights = scene_weights(judge.me.lane, now, &request.situation, minute);
    let threads = effort.planner.threads;
    let parts = Parts::of(judge, (&held, &without), weights, minute, threads);
    let speed = |id: u32| book.catalog.get(id).map_or(0.0, |item| item.speed);
    let walking = speed(id) * SECONDS_PER_SPEED;
    let gain = parts.scenes.iter().sum::<f64>() + walking;
    let place = Place {
        held: &without.held,
        weights,
        minute,
    };
    let (second, more) = second(judge, order, (item, gain), &place, threads);
    Some(Why {
        item,
        minute,
        gain,
        scenes: parts.scenes,
        walking,
        enemies: parts.enemies,
        stats: parts.stats,
        effects: parts.effects,
        second,
        calls: parts.calls + more,
    })
}
