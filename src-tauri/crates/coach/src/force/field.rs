//! Everyone who can be drawn, ready to fight at each of the moments.

use advisor::Situation;
use combat::Fighter;

use crate::book::Book;
use crate::future::Actor;
use crate::known::{Placed, Seat, LANES};
use crate::parallel;

/// While there are lanes, when they are over, around where matches end, and in the long ones.
pub const MINUTES: [f64; 4] = [10.0, 18.0, 26.0, 34.0];

struct Ready {
    /// Without a team around: what only helps company does nothing then.
    alone: Fighter,
    joined: Fighter,
}

pub(super) struct One {
    pub champion: String,
    moments: Vec<Ready>,
}

impl One {
    /// With the gold, the level, the items and the runes that are usual. `None` where no sheet
    /// describes the champion.
    fn new(book: &Book, champion: &str, lane: advisor::Lane) -> Option<One> {
        let ready = |&minute: &f64| {
            let seat = Seat::default();
            let actor = Actor::new(book, &Placed { seat, lane }, champion, minute);
            let held = actor.held_at(book, minute);
            let body = |alone| Some(book.body(&actor, minute, alone)?.with(&held));
            Some(Ready {
                alone: body(true)?,
                joined: body(false)?,
            })
        };
        Some(One {
            champion: champion.to_string(),
            moments: MINUTES.iter().map(ready).collect::<Option<_>>()?,
        })
    }

    pub fn at(&self, moment: usize, alone: bool) -> &Fighter {
        let ready = &self.moments[moment];
        if alone {
            &ready.alone
        } else {
            &ready.joined
        }
    }
}

pub(super) struct Field {
    /// Who plays each lane, in the order of `LANES`: whoever the table has a build for there.
    pub lanes: [Vec<One>; 5],
    /// A match nobody knows anything of.
    pub usual: Situation,
}

impl Field {
    pub fn new(book: &Book, threads: usize) -> Field {
        let lanes = LANES.map(|lane| {
            let all = book.typical.builds.keys();
            let played: Vec<&String> = all
                .filter(|id| book.typical.own(id, lane).is_some())
                .collect();
            let ready = parallel::map(threads, &played, |id| One::new(book, id, lane));
            ready.into_iter().flatten().collect()
        });
        Field {
            lanes,
            usual: book.usual(),
        }
    }
}
