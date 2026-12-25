//! The people of a match and the line-ups they fight in.

use super::scenarios::draws;
use crate::book::Book;
use crate::future::Actor;
use crate::known::{Filled, Placed};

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
        named.map(|&at| self.people[at].lead()).collect()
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
        party.named = there.filter_map(|(_, seat)| seat[0]).collect();
        for lineup in 0..count {
            let of = |side: &[Vec<Option<usize>>]| -> Vec<usize> {
                side.iter().filter_map(|seat| seat[lineup]).collect()
            };
            party.lineups.push(Lineup {
                allies: of(&allies),
                enemies: of(&enemies),
            });
        }
        party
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
            let start = self.people.len();
            let names = draws(book.typical.cast(placed.lane), first + at, count);
            let mut seat = Vec::new();
            for name in names {
                let same = |actor: &Actor| Some(actor.champion.as_str()) == name;
                let known = self.people[start..].iter().position(same);
                seat.push(match (known, name) {
                    (Some(at), _) => Some(start + at),
                    (None, Some(name)) => Some(self.add(book, placed, name, minute)),
                    (None, None) => None,
                });
            }
            out.push(seat);
        }
        out
    }

    fn add(&mut self, book: &Book, placed: &Placed, champion: &str, minute: f64) -> usize {
        self.people.push(Actor::new(book, placed, champion, minute));
        self.people.len() - 1
    }
}
