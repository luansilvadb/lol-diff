//! The ten of a match at one minute, ready to fight, with their items and without.

use advisor::{Held, Lane};
use combat::Fighter;
use fighters::Sheets;

use super::record::{Game, Played, Seen, TEAM};
use crate::book::Book;
use crate::future::{self, Actor};
use crate::parallel;
use crate::typical::Typical;

#[derive(Clone, Debug)]
pub struct Person {
    pub champion: String,
    pub lane: Lane,
    pub seen: Seen,
    pub full: Fighter,
    /// With no items at all.
    pub bare: Fighter,
}

#[derive(Clone, Debug)]
pub struct Moment {
    /// The place of the match in the list.
    pub game: u32,
    pub minute: f64,
    pub tier: String,
    /// The first five and the last five, and whether the first won.
    pub sides: [Vec<Person>; 2],
    pub first_won: bool,
}

impl Moment {
    /// Gold of a side over the other.
    pub fn lead(&self, side: usize) -> f64 {
        let gold = |side: &Vec<Person>| side.iter().map(|one| one.seen.gold).sum::<f64>();
        let [first, second] = self.sides.each_ref().map(gold);
        if side == 0 {
            first - second
        } else {
            second - first
        }
    }
}

fn person(book: &Book, played: &Played, minute: f64) -> Option<Person> {
    let lane = Lane::from_role(&played.lane)?;
    let seen = played.at.iter().find(|seen| seen.minute == minute)?;
    let usual = book.typical.build(&played.champion, lane);
    let actor = Actor::seen(
        book,
        &future::Seen {
            champion: &played.champion,
            lane,
            minute,
            level: seen.level,
            gold: seen.gold,
            items: &seen.items,
            keystone: usual
                .and_then(|build| build.runes.first().copied())
                .unwrap_or(0),
            spells: usual.map_or(&[], |build| build.spells.as_slice()),
        },
    );
    let body = book.body(&actor, minute, false)?;
    Some(Person {
        champion: played.champion.clone(),
        lane,
        seen: seen.clone(),
        full: body.with(&actor.held_at(book, minute)),
        bare: body.with(&Held::default()),
    })
}

fn moment(book: &Book, (at, game): (u32, &Game), minute: f64) -> Option<Moment> {
    let people = game.players.iter().map(|one| person(book, one, minute));
    let mut first: Vec<Person> = people.collect::<Option<_>>()?;
    let second = first.split_off(TEAM);
    let one = game.players.first()?;
    Some(Moment {
        game: at,
        minute,
        tier: one.tier.clone(),
        sides: [first, second],
        first_won: one.win,
    })
}

/// `make` of every match at each of `minutes` it lasted to. `games` come with their places in the
/// list.
pub fn moments<R: Send>(
    (sheets, typical): (&Sheets, &Typical),
    games: &[(u32, &Game)],
    minutes: &[f64],
    threads: usize,
    make: &(dyn Fn(&Moment) -> R + Sync),
) -> Vec<R> {
    let book = Book::new(sheets, typical);
    let one = |&game: &(u32, &Game)| -> Vec<R> {
        let all = minutes
            .iter()
            .filter_map(|&minute| moment(&book, game, minute));
        all.map(|moment| make(&moment)).collect()
    };
    parallel::map(threads, games, one)
        .into_iter()
        .flatten()
        .collect()
}
