//! Everyone who may be picked, as they usually are at each minute a draft is fought at.

use advisor::Lane;
use combat::Fighter;

use super::clock::MINUTES;
use crate::book::Book;
use crate::future::Actor;
use crate::known::{Placed, Seat};

/// A champion in a lane, with its usual build.
pub(super) struct Stand {
    /// By place in `MINUTES`: with a team around, and alone.
    at: Vec<[Fighter; 2]>,
}

impl Stand {
    /// `None` when no sheet describes the champion.
    pub fn of(book: &Book, champion: &str, lane: Lane) -> Option<Stand> {
        let placed = Placed {
            seat: Seat::at(champion, lane),
            lane,
        };
        let actor = Actor::new(book, &placed, champion, 0.0);
        let one = |minute: f64, alone: bool| {
            let held = actor.held_at(book, minute);
            Some(book.body(&actor, minute, alone)?.with(&held))
        };
        let both = |minute: f64| Some([one(minute, false)?, one(minute, true)?]);
        let at: Option<Vec<_>> = MINUTES.into_iter().map(both).collect();
        Some(Stand { at: at? })
    }

    pub fn at(&self, minute: usize, alone: bool) -> &Fighter {
        &self.at[minute][usize::from(alone)]
    }
}
