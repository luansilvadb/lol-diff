//! When each part and item of an order is ready, trip by trip.

mod bag;
mod given;
mod held;
mod player;
mod read;
mod shop;
mod visits;

pub(crate) use bag::Bag;
pub use player::{Owned, Player, Slots};
pub use visits::visit_gap;
pub(crate) use visits::{visit_times, FIRST_WAIT};

use crate::catalog::Catalog;
use crate::economy::income::projected_gold;
use crate::lane::Lane;

/// How the first trip of a timeline goes.
#[derive(Clone, Copy, Debug)]
pub enum Opening<'a> {
    /// Nothing is bought before this minute.
    At(f64),
    /// The player is shopping now and takes exactly these; the order goes on from there.
    Now(&'a [u32]),
}

#[derive(Clone, Debug)]
pub struct Timeline {
    lane: Lane,
    ranged: bool,
    /// The inventory from each minute on.
    states: Vec<(f64, Bag)>,
    completions: Vec<(u32, f64)>,
    sold: Vec<u32>,
    /// How many of `sold` were sold on the opening trip.
    sold_at_opening: usize,
    gold_left: f64,
}

impl Timeline {
    /// Follows `order` from the player's real gold and inventory, earning at their own pace.
    pub fn run(
        catalog: &Catalog,
        player: &Player,
        order: &[u32],
        opening: Opening<'_>,
        until: f64,
    ) -> Timeline {
        Timeline::run_paced(catalog, player, order, opening, until, 1.0)
    }

    /// `run` with the income still to come multiplied by `income`.
    pub(crate) fn run_paced(
        catalog: &Catalog,
        player: &Player,
        order: &[u32],
        opening: Opening<'_>,
        until: f64,
        income: f64,
    ) -> Timeline {
        let mut shopper = shop::Shopper {
            catalog,
            slots: player.slots,
            ranged: player.ranged,
            bag: Bag::from_owned(catalog, &player.owned),
            gold: player.gold,
            next: 0,
            completed: Vec::new(),
            sold: Vec::new(),
            listed: matches!(opening, Opening::Now(_)),
            free_boots: player.awaits_boots(catalog),
        };
        let now = player.minute;
        shopper.receive(now, now);
        let mut states = vec![(now, shopper.bag.clone())];
        let (first, mut gold_left) = match opening {
            Opening::At(minute) => (minute.max(now), player.gold),
            Opening::Now(basket) => {
                for &id in basket {
                    if shopper.buy(order, id, now) && order.contains(&id) {
                        shopper.completed.push((id, now));
                    }
                }
                states.push((now, shopper.bag.clone()));
                (now + visit_gap(now), shopper.gold)
            }
        };
        shopper.listed = false;
        let sold_at_opening = shopper.sold.len();
        let mut earned = player.earned;
        for at in visit_times(first, until) {
            shopper.wait(&mut states, at);
            let usual = projected_gold(player.lane, now, player.earned, at);
            let total = player.earned + income * (usual - player.earned);
            shopper.gold += total - earned;
            earned = total;
            shopper.visit(order, at);
            if states.last().is_some_and(|(_, bag)| *bag != shopper.bag) {
                states.push((at, shopper.bag.clone()));
            }
        }
        shopper.wait(&mut states, until);
        if matches!(opening, Opening::At(_)) {
            gold_left = shopper.gold;
        }
        Timeline {
            lane: player.lane,
            ranged: player.ranged,
            states,
            completions: shopper.completed,
            sold: shopper.sold,
            sold_at_opening,
            gold_left,
        }
    }
}
