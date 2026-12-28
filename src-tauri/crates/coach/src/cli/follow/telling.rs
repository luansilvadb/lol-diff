//! Puts what was said of what was brought to a match together with what became of it.

use coach::follow::{hidden, page_id, Bringing, Brought, Decision, Made, Teller, Told, BEFORE};
use coach::matches::Class;

use crate::cli::load::Data;

/// Runes there are in a page.
const RUNES: usize = 6;

/// Two spells as one number, whatever the order they were taken in.
pub fn both(spells: &[u32]) -> u32 {
    let low = spells.iter().min().copied().unwrap_or(0);
    low * 100 + spells.iter().max().copied().unwrap_or(0)
}

/// The row of a tree a lesser rune is of, apart for the second tree: only those who took another
/// rune of that row are held against whoever took it.
fn row(data: &Data, (at, id): (usize, u32)) -> Option<usize> {
    let rune = data.sheets.runes().find(|rune| rune.id == id)?;
    let second = usize::from(at >= 4) * 100_000;
    Some(second + rune.tree as usize * 10 + usize::from(rune.row))
}

pub fn whole(one: &Decision) -> bool {
    one.runes.len() == RUNES && one.spells.len() == 2
}

/// What names a choice among keystones (0), pages (1) or spells (2), by the runes and the spells of
/// who made it.
fn named(data: &Data, of: usize, runes: &[u32], spells: &[u32]) -> u32 {
    match of {
        0 => runes.first().copied().unwrap_or(0),
        1 => page_id(&data.sheets, runes),
        _ => both(spells),
    }
}

/// What was brought to the matches of a champion, counted in the way items are.
fn counted(all: &[Decision], seed: u64, id: impl Fn(&Decision) -> u32) -> Made {
    let whole = all.iter().filter(|one| whole(one));
    Made::counted(whole.map(|one| (one.lane(), BEFORE, hidden(one.key(), seed), id(one))))
}

/// What is known of a champion before any of its matches is asked about.
pub struct Champion<'a> {
    data: &'a Data,
    all: &'a [Decision],
    seed: u64,
    class: Class,
    /// Of keystones, pages and spells.
    made: [Made; 3],
}

impl<'a> Champion<'a> {
    pub fn new(data: &'a Data, all: &'a [Decision], seed: u64, class: Class) -> Champion<'a> {
        let id = |of, one: &Decision| named(data, of, &one.runes, &one.spells);
        Champion {
            data,
            all,
            seed,
            class,
            made: [0, 1, 2].map(|of| counted(all, seed, |one| id(of, one))),
        }
    }

    fn lesser(&self, one: &Decision, said: &Bringing, teller: &mut Teller, out: &mut Vec<Told>) {
        for &(rune, worth) in &said.lesser {
            let at = one.runes.iter().position(|&id| id == rune);
            let Some(row) = at.and_then(|at| row(self.data, (at, rune))) else {
                continue;
            };
            let three = [rune; 3];
            let mut told = teller.brought(
                one,
                self.class,
                &Made::default(),
                three,
                vec![(rune, worth)],
            );
            told.spot.step = row;
            out.push(told);
        }
    }

    /// Puts what was said of the match of the decision `at` together with what became of it.
    pub fn tell(&self, at: usize, said: &Bringing, teller: &mut Teller, out: &mut Brought) {
        let one = &self.all[at];
        let spells = said.spells.iter();
        let worth = [
            said.keystones.clone(),
            said.pages.clone(),
            spells.map(|(two, value)| (both(two), *value)).collect(),
        ];
        let half = hidden(one.key(), self.seed);
        let lists = [&mut out.keystones, &mut out.pages, &mut out.spells];
        let each = lists.into_iter().zip(&self.made).zip(worth).enumerate();
        for (of, ((list, made), worth)) in each {
            let id = |runes: &[u32], spells: &[u32]| named(self.data, of, runes, spells);
            let Some(usual) = made.usual(one.lane(), BEFORE, half, |_| true) else {
                continue;
            };
            let best = id(&said.page.runes, &said.page.spells);
            let three = [id(&one.runes, &one.spells), best, usual];
            list.push(teller.brought(one, self.class, made, three, worth));
        }
        self.lesser(one, said, teller, &mut out.lesser);
    }
}
