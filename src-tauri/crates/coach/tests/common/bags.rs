//! Made-up bags of made-up matches.

use coach::matches::{Bag, Class, Pieces, Situation};
use coach::Lane;

use super::Draw;

/// Somewhere between -1 and 1.
pub fn chance(draw: &mut Draw) -> f64 {
    draw.below(2001) as f64 / 1000.0 - 1.0
}

/// Nothing is seen in it, and nobody is ahead.
pub fn bag(game: u32, minute: f64, won: bool) -> Bag {
    Bag {
        game,
        minute,
        champion: String::new(),
        lane: Lane::Top,
        class: Class::Fighter,
        won,
        gold: 8.0,
        level: 10.0,
        lead: 0.0,
        situation: Situation::Even,
        stats: Default::default(),
        value: Pieces::default(),
        rest: [0.0; 4],
    }
}
