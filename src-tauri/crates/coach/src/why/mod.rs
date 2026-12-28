//! What an item of a recommendation is there for: in which fights it works, against whom, by its
//! numbers or by which of its effects, and what would take its place.
//!
//! Everything is told at one moment, a little after the item is ready, with what I will be holding
//! then: it is the item's own value and not the path's, and cheap enough for a card on the screen.

mod gains;
mod instead;
mod look;
mod parts;
mod versions;

use advisor::worth_of;
use fighters::Sheets;
use serde::{Deserialize, Serialize};

pub use gains::{gains, Gain};
pub use look::{is_long, Of};

use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::problem::Problem;
use crate::typical::Typical;

/// What each of these does in lane trades, encounters and team fights, in the order `Why` tells
/// the whole of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ByScene {
    pub enemies: Vec<(String, [f64; 3])>,
    pub stats: [f64; 3],
    pub effects: Vec<(String, [f64; 3])>,
}

/// Why an item is worth buying. Everything is in seconds of fighting a minute, the unit of
/// `Answer::gain`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Why {
    pub item: u32,
    /// The minute it is told at.
    pub minute: f64,
    /// It only comes in a match longer than usual.
    pub long: bool,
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
    /// `enemies`, `stats` and `effects`, by kind of fight.
    pub by_scene: ByScene,
    /// The best other item to have in its place at that minute, and how far behind it is, price
    /// counted. Below 0 it is ahead: the order chose this one for the whole match, and by then the
    /// other would do as well or better.
    pub second: Option<(u32, f64)>,
    /// Fights run.
    pub calls: usize,
}

fn whole(all: &[(String, [f64; 3])]) -> Vec<(String, f64)> {
    let whole = all.iter();
    let whole = whole.map(|(name, by_scene)| (name.clone(), by_scene.iter().sum()));
    whole.collect()
}

/// Why `item` is in `order`, the order of an answer to the same match. `None` when it is not, or
/// when no sheet describes my champion.
pub fn why(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    order: &[u32],
    item: u32,
    effort: &Effort,
) -> Option<Why> {
    let all = why_all(sheets, typical, known, order, &[item], effort);
    all.ok()?.pop()
}

/// `why` for several items of `order` at once, in much less time than one by one. The ones it
/// would have nothing to say of are left out.
pub fn why_all(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    order: &[u32],
    items: &[u32],
    effort: &Effort,
) -> Result<Vec<Why>, Problem> {
    why_beside(sheets, typical, known, &[(order, items)], effort)
}

/// `why_all` of the first of `orders`, followed by the items of the others, which are only named
/// beside it: all by the same fights, and with nothing of what could take their place. Looking for
/// that is most of the work, and no reason in words comes of it.
pub fn why_beside(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    orders: &[Of],
    effort: &Effort,
) -> Result<Vec<Why>, Problem> {
    let book = Book::new(sheets, typical);
    let (asked, looks, first) = look::looked(&book, known, orders, effort)?;
    let (judge, threads) = (&asked.judge, effort.planner.threads);
    let parts = parts::parts(judge, &looks, threads);
    let order = orders.first().map_or(&[][..], |(order, _)| order);
    let own = looks.get(..first).unwrap_or_default();
    let mut seconds = instead::seconds(judge, order, own, threads).into_iter();
    let all = looks.iter().zip(parts).map(|(look, parts)| {
        let mut why = told(look, parts);
        if let Some(second) = seconds.next() {
            let mine = why.gain - worth_of(book.catalog.price(look.item));
            why.second = second.best.map(|(value, id)| (id, mine - value));
            why.calls += second.calls;
        }
        why
    });
    effort.stop.unless(all.collect())
}

/// `Why` as the parts of an item tell it.
fn told(look: &look::Look, parts: parts::Parts) -> Why {
    let by_scene = parts.by_scene;
    Why {
        item: look.item,
        minute: look.minute,
        long: look.long,
        gain: parts.scenes.iter().sum::<f64>() + look.walking,
        scenes: parts.scenes,
        walking: look.walking,
        enemies: whole(&by_scene.enemies),
        stats: by_scene.stats.iter().sum(),
        effects: whole(&by_scene.effects),
        by_scene,
        second: None,
        calls: parts.calls,
    }
}
