//! How often each kind of fight happens in real matches, for each lane and minute: what the
//! weights of `advisor` are made from. For development only.
//!
//! Totals say how often people die, how many help with each kill and how that grows with the
//! match. Files that tell every kill also say it minute by minute, and who was there.

mod curves;
mod fights;
mod finders;
mod kills;
mod kind;
mod totals;

pub(crate) use kind::kind;

pub use curves::{curves, Curves};
pub use finders::{caught, likelihood, Caught};
pub use kills::{by_kill, Told, SPAN};
pub use totals::{totals, Totals};

use advisor::Lane;

use super::lanes::settle;
use super::Played;
use crate::book::Book;
use crate::known::LANES;

/// Where each of the ten stands, by their place in the match.
struct Seats {
    lanes: [Lane; 10],
    /// The team, 0 or 1.
    side: [usize; 10],
}

/// `None` when it is not two teams of five.
fn seats(book: &Book, played: &Played) -> Option<Seats> {
    let mut out = Seats {
        lanes: [Lane::Middle; 10],
        side: [0; 10],
    };
    let mut teams: Vec<u32> = played.players.iter().map(|p| p.team).collect();
    teams.sort_unstable();
    teams.dedup();
    if played.players.len() != out.lanes.len() || teams.len() != 2 {
        return None;
    }
    for (side, team) in teams.into_iter().enumerate() {
        let all = played.players.iter().enumerate();
        let (places, five): (Vec<usize>, Vec<_>) = all.filter(|(_, p)| p.team == team).unzip();
        let five = <[_; 5]>::try_from(five).ok()?;
        for (at, lane) in places.into_iter().zip(settle(book, &five)) {
            (out.lanes[at], out.side[at]) = (lane, side);
        }
    }
    Some(out)
}

fn place(lane: Lane) -> usize {
    LANES.iter().position(|&l| l == lane).unwrap_or_default()
}
