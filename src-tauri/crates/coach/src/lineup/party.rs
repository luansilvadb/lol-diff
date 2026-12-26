//! The people of a match and the line-ups they fight in.

use super::scenarios::{draws, turn};
use crate::book::Book;
use crate::future::Actor;
use crate::known::{Filled, Placed};
use crate::typical::Build;

/// One set of people on the field, by their place in `Party::people`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Lineup {
    pub allies: Vec<usize>,
    pub enemies: Vec<usize>,
}

/// Everyone who may be on the field, me left out, each one once.
pub(crate) struct Party {
    pub people: Vec<Actor>,
    pub lineups: Vec<Lineup>,
    /// The enemies who are really there, whatever the line-up. The others are average by
    /// construction: they threaten through the fights, never by being ahead.
    pub named: Vec<usize>,
}

impl Party {
    /// Gold each of the named has over what is usual.
    pub fn leads(&self) -> Vec<f64> {
        let named = self.named.iter();
        let people = named.filter_map(|&at| self.people.get(at));
        people.map(Actor::lead).collect()
    }

    /// `count` line-ups, or one where everybody is known.
    pub fn new(book: &Book, filled: &Filled, count: usize) -> Party {
        let named = |placed: &Placed| placed.seat.champion.is_some();
        let known = filled.mine[1..].iter().chain(&filled.theirs).all(named);
        let count = if known { 1 } else { count.max(1) };
        let mut party = Party {
            people: Vec::new(),
            lineups: Vec::new(),
            named: Vec::new(),
        };
        let allies = party.sit(book, &filled.mine[1..], 0, filled.minute, count);
        let enemies = party.sit(book, &filled.theirs, 4, filled.minute, count);
        let there = filled
            .theirs
            .iter()
            .zip(&enemies)
            .filter(|(placed, _)| named(placed));
        party.named = there.filter_map(|(_, seat)| *seat.first()?).collect();
        for lineup in 0..count {
            let of = |side: &[Vec<Option<usize>>]| -> Vec<usize> {
                let there = side.iter().filter_map(|seat| *seat.get(lineup)?);
                there.collect()
            };
            party.lineups.push(Lineup {
                allies: of(&allies),
                enemies: of(&enemies),
            });
        }
        party
    }

    /// The same party with each known enemy buying in another order that is as good for them.
    /// `None` when the table tells of none.
    pub fn otherwise(book: &Book, filled: &Filled, count: usize) -> Option<Party> {
        let mut party = Party::new(book, filled, count);
        let mut changed = false;
        for placed in &filled.theirs {
            let champion = placed.seat.champion.as_deref();
            let build = champion.and_then(|id| book.typical.build(id, placed.lane));
            let Some((champion, build)) = champion.zip(build) else {
                continue;
            };
            let Some(tied) = build.ties.first() else {
                continue;
            };
            let build = Build {
                order: tied.order.clone(),
                ..build.clone()
            };
            let same = |(at, person): &(usize, &mut Actor)| {
                let known = party.named.contains(at);
                known && person.champion == champion && person.lane == placed.lane
            };
            if let Some((_, person)) = party.people.iter_mut().enumerate().find(same) {
                *person = Actor::buying(book, placed, champion, build, filled.minute);
                changed = true;
            }
        }
        changed.then_some(party)
    }

    /// Who takes each seat in each line-up. `first` numbers the seats over both teams.
    fn sit(
        &mut self,
        book: &Book,
        seats: &[Placed],
        first: usize,
        minute: f64,
        count: usize,
    ) -> Vec<Vec<Option<usize>>> {
        let mut out = Vec::new();
        for (at, placed) in seats.iter().enumerate() {
            if let Some(champion) = &placed.seat.champion {
                let person = self.add(book, placed, champion, minute);
                out.push(vec![Some(person); count]);
                continue;
            }
            out.push(self.stand_in(book, placed, first + at, minute, count));
        }
        out
    }

    /// Who stands in for an unknown player in each line-up. The same champion comes with one of
    /// its builds once and with another the next time, where it has several as good.
    fn stand_in(
        &mut self,
        book: &Book,
        placed: &Placed,
        seat: usize,
        minute: f64,
        count: usize,
    ) -> Vec<Option<usize>> {
        let mut met: Vec<(&str, Vec<u32>, usize)> = Vec::new();
        let names = draws(book.typical.cast(placed.lane), seat, count);
        let mut one = |name: &str| {
            let build = book.typical.build(name, placed.lane);
            let mut build = build.cloned().unwrap_or_default();
            let times = met
                .iter()
                .filter(|(champion, ..)| *champion == name)
                .count();
            build.order = build.order_at(turn(seat, times)).to_vec();
            let same = |(champion, order, _): &&(&str, Vec<u32>, usize)| {
                *champion == name && *order == build.order
            };
            let known = met.iter().find(same).map(|(.., person)| *person);
            let person = known.unwrap_or(self.people.len());
            met.push((
                book.champion(name)?.id.as_str(),
                build.order.clone(),
                person,
            ));
            if known.is_none() {
                self.people
                    .push(Actor::buying(book, placed, name, build, minute));
            }
            Some(person)
        };
        names.into_iter().map(|name| one(name?)).collect()
    }

    fn add(&mut self, book: &Book, placed: &Placed, champion: &str, minute: f64) -> usize {
        self.people.push(Actor::new(book, placed, champion, minute));
        self.people.len() - 1
    }
}
