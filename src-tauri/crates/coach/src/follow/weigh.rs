//! What going for each finished item now is worth: the account of `advisor`, made short enough to be
//! asked hundreds of thousands of times. Every item is looked at in a few fights, and the best of
//! them in all the fights of the engine at one moment; gold and time then say when each is there.

use advisor::economy::income::projected_gold;
use advisor::{outlook, Held, Opening, Player, Timeline};
use serde::{Deserialize, Serialize};

use super::choice::choices;
use super::look::Look;
use crate::advise::{opening, Question};
use crate::book::Book;
use crate::judge::{Duels, How};
use crate::known::Match;
use crate::tested::Allowed;

/// Minutes from now that an item is looked at: soon after it is there. With this, `CLOSE` and `TAIL`
/// as they are, it goes for what the whole search goes for in 148 of 200 decisions (`--whole`).
const AHEAD: f64 = 9.0;
/// Items looked at in all the fights, after a first look in few.
const CLOSE: usize = 4;
/// Fights of each kind in the first look.
const GLANCE: usize = 1;
/// Gold that is left once the item is there brings what it does in the usual item, up to so much of it.
const TAIL: f64 = 6000.0;
/// So much gold that anything can be bought.
const RICH: f64 = 1e6;
/// Minutes ahead that count.
const MINUTES: usize = 30;

/// What an item brings once it is there, in seconds a minute, and the gold still to be spent on it.
#[derive(Clone, Copy, Debug)]
struct Gain {
    id: u32,
    gain: f64,
    missing: f64,
}

/// What came of asking about one decision, in seconds of fighting a minute over the rest of the match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Weighed {
    /// The one the engine goes for. None where it has nothing to choose from.
    pub best: Option<u32>,
    /// The items looked at closely, and what going for each is worth over buying nothing.
    pub close: Vec<(u32, f64)>,
    /// How many there were to choose from.
    pub choices: usize,
}

pub(super) struct Asking<'a, 'b> {
    asked: &'a Question<'b>,
    look: Look<'a, 'b>,
    /// What I hold and will hold if nothing is bought.
    base: Held,
}

/// The question with everything the champion has tried to choose from. Which items are of any use is
/// not asked: what was tried is, and asking takes longer than all the rest.
pub(super) fn asked<'b>(book: &'b Book<'b>, known: &Match, how: How) -> Option<Question<'b>> {
    let mut asked = opening(book, known, how, 1)?;
    asked.cut.kept = book.items.iter().map(|sheet| sheet.id).collect();
    asked.allow(known, Allowed::to_me(&asked.judge));
    Some(asked)
}

impl<'a, 'b> Asking<'a, 'b> {
    pub fn new(asked: &'a Question<'b>) -> Self {
        let look = Look::new(&asked.judge, &asked.request.situation, AHEAD);
        let mut out = Asking {
            asked,
            look,
            base: Held::default(),
        };
        out.base = out.held(None).0;
        out
    }

    /// What is held at the minute looked at if `id` is bought now, and what it costs.
    fn held(&self, id: Option<u32>) -> (Held, f64) {
        let (player, catalog) = (&self.asked.request.player, &self.asked.judge.book.catalog);
        let rich = Player {
            gold: RICH,
            ..player.clone()
        };
        let order: Vec<u32> = id.into_iter().collect();
        let opening = Opening::Now(&order);
        let line = Timeline::run(catalog, &rich, &order, opening, player.minute);
        let held = line.held_at(catalog, self.look.minute());
        (held, RICH - line.gold_left())
    }

    /// What each of `ids` brings, by the `most` heaviest fights of each kind.
    fn gains(&self, ids: &[u32], most: usize) -> Vec<Gain> {
        let base = self.look.worth(&self.base, most);
        let gain = |&id: &u32| {
            let (held, missing) = self.held(Some(id));
            Gain {
                id,
                gain: self.look.worth(&held, most) - base,
                missing: missing.max(1.0),
            }
        };
        ids.iter().map(gain).collect()
    }

    /// Those gains over the rest of the match: a share of the item as its parts are bought, all of
    /// it from then on, and what the gold after it brings at `rate`. `doubted` takes from each what
    /// it has to be ahead by while it is held, which tells them apart and is no part of its worth.
    fn paths(&self, gains: &[Gain], rate: f64, doubted: bool) -> Vec<(u32, f64)> {
        let player = &self.asked.request.player;
        let now = player.minute;
        let cuts: Vec<f64> = (0..=MINUTES).map(|step| now + step as f64).collect();
        let spans = outlook(player.lane, now, &self.asked.request.situation, &cuts);
        let money = |minute: f64| {
            let earned = projected_gold(player.lane, now, player.earned, minute);
            player.gold + earned - player.earned
        };
        let catalog = &self.asked.judge.book.catalog;
        let held: Vec<u32> = player.owned.iter().map(|one| one.id).collect();
        let path = |one: &Gain| {
            let cost = self.asked.request.handicap.of(catalog, &held, one.id);
            let cost = if doubted { cost } else { 0.0 };
            let value = spans.iter().map(|span| {
                let gold = money(span.minute);
                let there = (gold / one.missing).min(1.0);
                let after = (gold - one.missing).clamp(0.0, TAIL);
                span.weight * (there * (one.gain - cost) + rate * after)
            });
            (one.id, value.sum())
        };
        gains.iter().map(path).collect()
    }
}

/// What a piece of gold brings in the usual item.
fn rate(gains: &[Gain]) -> f64 {
    let each = gains.iter().map(|one| (one.gain / one.missing).max(0.0));
    let mut each: Vec<f64> = each.collect();
    each.sort_by(f64::total_cmp);
    each.get(each.len() / 2).copied().unwrap_or(0.0)
}

fn best(paths: &[(u32, f64)]) -> Option<u32> {
    let better = |a: &&(u32, f64), b: &&(u32, f64)| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0));
    paths.iter().max_by(better).map(|&(id, _)| id)
}

/// What the engine goes for in `known`, and what going for each of `others` is worth beside it. They
/// are only looked at once it has chosen.
pub(super) fn weigh(book: &Book, known: &Match, others: &[u32], duels: &Duels) -> Option<Weighed> {
    let how = How {
        duels: Some(duels.clone()),
        ..How::default()
    };
    let asked = asked(book, known, how)?;
    let asking = Asking::new(&asked);
    let all = choices(&asked);
    let glance = asking.gains(&all, GLANCE);
    let mut first = asking.paths(&glance, rate(&glance), true);
    first.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let short: Vec<u32> = first.iter().take(CLOSE).map(|&(id, _)| id).collect();
    let mut close = asking.gains(&short, usize::MAX);
    let rate = rate(&close);
    let best = best(&asking.paths(&close, rate, true));
    let mut left = others.to_vec();
    left.retain(|id| !short.contains(id));
    left.dedup();
    close.extend(asking.gains(&left, usize::MAX));
    Some(Weighed {
        best,
        close: asking.paths(&close, rate, false),
        choices: all.len(),
    })
}
