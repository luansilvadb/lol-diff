//! The ten seats of a match, every one with a lane, known players first.

use advisor::Lane;

use super::lanes::{assign, Claim, LANES};
use super::{Match, Seat};
use crate::book::Book;

/// A seat with its lane settled. A champion no sheet describes counts as unknown.
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub seat: Seat,
    pub lane: Lane,
}

/// The match with nothing missing but the champions nobody knows yet.
#[derive(Clone, Debug)]
pub(crate) struct Filled {
    pub minute: f64,
    /// Me first, and everyone else of both teams in the order of `LANES`, whatever the order they
    /// were listed in.
    pub mine: [Placed; 5],
    pub theirs: [Placed; 5],
}

/// No match goes on for longer than this; past it a clock is broken.
const LONGEST: f64 = 90.0;

pub(crate) fn fill(book: &Book, known: &Match) -> Filled {
    let minute = if known.minute.is_finite() {
        known.minute.clamp(0.0, LONGEST)
    } else {
        0.0
    };
    let mine: Vec<&Seat> = std::iter::once(&known.me).chain(&known.allies).collect();
    let theirs: Vec<&Seat> = known.enemies.iter().collect();
    let (mut mine, mut theirs) = (place(book, &mine), place(book, &theirs));
    let lane = |placed: &Placed| LANES.iter().position(|&lane| lane == placed.lane);
    mine[1..].sort_by_key(lane);
    theirs.sort_by_key(lane);
    Filled {
        minute,
        mine,
        theirs,
    }
}

fn place(book: &Book, given: &[&Seat]) -> [Placed; 5] {
    let seats: [Seat; 5] = std::array::from_fn(|at| {
        let mut seat = given.get(at).copied().cloned().unwrap_or_default();
        seat.champion = seat.champion.filter(|id| book.knows(id));
        seat
    });
    let claims = std::array::from_fn(|at| {
        let champion = seats[at]
            .champion
            .as_deref()
            .and_then(|id| book.champion(id));
        Claim::of(champion, seats[at].lane)
    });
    let lanes = assign(&claims);
    let mut placed = seats.into_iter().zip(lanes);
    std::array::from_fn(|at| match placed.next() {
        Some((seat, lane)) => Placed { seat, lane },
        // Five in, five out: never reached.
        None => Placed {
            seat: Seat::default(),
            lane: LANES[at],
        },
    })
}
