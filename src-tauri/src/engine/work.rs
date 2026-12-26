//! What is run once a question has its turn: the fights, out of the way of the game.

use ::engine::plan::{effort, whole_card, Book, Effort, Plan, Stop};
use ::engine::screens::{WhyCard, WhyRequest};
use ::engine::Db;

use super::priority::GiveWay;

// A recommendation is no faster on more.
const MOST_THREADS: usize = 8;

/// The base a question is asked over.
pub struct Over<'a> {
    pub id: (u32, u32),
    pub db: &'a Db,
    pub book: &'a Book,
}

// The game comes first: at most half of the processor.
fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    (cores / 2).clamp(1, MOST_THREADS)
}

fn until(stop: &Stop) -> Effort {
    Effort { stop: stop.clone(), ..effort(threads()) }
}

/// The next step of `plan`; None when it was called off.
pub fn further(over: &Over, plan: Plan, stop: &Stop) -> Option<Plan> {
    let _quiet = GiveWay::now();
    plan.further(over.db, over.book, &until(stop))
}

/// All that weighed in what a "?" card asks about; None when it was called off.
pub fn whole(over: &Over, request: &WhyRequest, stop: &Stop) -> Option<WhyCard> {
    let _quiet = GiveWay::now();
    whole_card(over.db, over.book, request, &until(stop))
}
