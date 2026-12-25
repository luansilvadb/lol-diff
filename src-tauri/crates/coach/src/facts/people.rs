//! The people of a match that is over, put back in their places.

use advisor::Lane;

use super::lanes::settle;
use super::{Played, Player};
use crate::book::Book;
use crate::future::{Actor, Ended};
use crate::known::LANES;
use crate::typical::SMITE;

/// The five of a team in the order of `LANES`, or what is wrong with them.
pub(super) fn seated<'p>(
    book: &Book,
    played: &'p Played,
    team: u32,
) -> Result<[&'p Player; 5], String> {
    let five: Vec<&Player> = played.players.iter().filter(|p| p.team == team).collect();
    let five: [&Player; 5] = five.try_into().map_err(|_| "not five against five")?;
    // Other modes have neither lanes nor a jungle, and their fights are not the ones simulated.
    if five.iter().filter(|p| p.spells.contains(&SMITE)).count() != 1 {
        return Err("a team without one jungler".to_string());
    }
    let lanes = settle(book, &five);
    let mut seats = five;
    for (player, lane) in five.into_iter().zip(lanes) {
        let place = LANES.iter().position(|&l| l == lane);
        seats[place.unwrap_or_default()] = player;
    }
    Ok(seats)
}

/// A player of a match that is over, as they were at `minute`.
pub(super) fn actor(
    book: &Book,
    played: &Played,
    player: &Player,
    lane: Lane,
    minute: f64,
) -> Actor {
    let ended = Ended {
        champion: &player.champion,
        lane,
        minutes: played.minutes,
        level: player.level,
        gold: player.gold,
        items: &player.items,
        keystone: player.keystone,
        spells: &player.spells,
    };
    Actor::past(book, &ended, minute)
}
