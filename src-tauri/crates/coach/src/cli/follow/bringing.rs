//! Asks what to bring to the matches of each champion, once a match.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use coach::follow::{
    brings, champions, decisions, hidden, name, pages_of, Bringing, Brought, Decision, Made, Page,
    Teller, BEFORE,
};
use coach::matches::Class;
use coach::{Lane, Typical};

use super::asked::Asked;
use super::kept::{answers, folder as kept};
use crate::cli::load::{read, write, Data};

/// A lane with a smaller part of a champion's matches than this is left out.
const OWN_LANE: f64 = 0.1;
/// Runes there are in a page.
const RUNES: usize = 6;

/// The best page of each keystone in one lane, and in each lane of every champion.
type InLane = (Lane, Vec<Page>);
type Pages = BTreeMap<String, Vec<InLane>>;

/// What names a choice, by the runes and the spells of who made it.
type Id<'a> = &'a dyn Fn(&[u32], &[u32]) -> u32;

/// Two spells as one number, whatever the order they were taken in.
pub fn both(spells: &[u32]) -> u32 {
    let low = spells.iter().min().copied().unwrap_or(0);
    low * 100 + spells.iter().max().copied().unwrap_or(0)
}

/// The keystone and the second tree as one number.
fn page(data: &Data, runes: &[u32]) -> u32 {
    let second = data
        .sheets
        .runes()
        .find(|rune| Some(&rune.id) == runes.get(4));
    runes.first().map_or(0, |keystone| keystone * 10_000) + second.map_or(0, |rune| rune.tree)
}

fn whole(one: &Decision) -> bool {
    one.runes.len() == RUNES && one.spells.len() == 2
}

/// Looks for the pages of every champion at once: it takes a thread seconds for each.
fn pages(folder: &Path, asked: &Asked, known: (&Data, &Typical)) -> Result<Pages, String> {
    let path = kept().join("paginas.json");
    let mut out: Pages = if asked.kept && path.exists() {
        read(&path)?
    } else {
        Pages::new()
    };
    let mut wanted = Vec::new();
    for file in champions(folder, asked.champion.as_deref())? {
        if out.contains_key(name(&file)) {
            continue;
        }
        let all = decisions(&file)?;
        for lane in [
            Lane::Top,
            Lane::Jungle,
            Lane::Middle,
            Lane::Bottom,
            Lane::Support,
        ] {
            let there = all.iter().filter(|one| one.lane() == lane).count();
            if there as f64 >= OWN_LANE * all.len() as f64 {
                wanted.push((name(&file).to_string(), lane));
            }
        }
    }
    let found = pages_of((&known.0.sheets, known.1), &wanted, asked.threads);
    for ((champion, lane), pages) in wanted.into_iter().zip(found) {
        out.entry(champion).or_default().push((lane, pages));
    }
    write(&path, &out)?;
    Ok(out)
}

/// What was brought to the matches of a champion, counted in the way items are.
fn counted(all: &[Decision], seed: u64, id: impl Fn(&Decision) -> u32) -> Made {
    let whole = all.iter().filter(|one| whole(one));
    Made::counted(whole.map(|one| (one.lane(), BEFORE, hidden(one.key(), seed), id(one))))
}

fn of_champion(
    (champion, all, pages): (&str, &[Decision], &[InLane]),
    asked: &Asked,
    (data, typical): (&Data, &Typical),
    (teller, out): (&mut Teller, &mut Brought),
) -> Result<usize, String> {
    let of = |lane: Lane| pages.iter().find(|(other, _)| *other == lane);
    let fits = |at: usize| whole(&all[at]) && of(all[at].lane()).is_some();
    let question = |new: &[usize]| -> Vec<Option<Bringing>> {
        let pages = |one: &Decision| of(one.lane()).map_or(&[][..], |(_, pages)| pages);
        let one = |&at: &usize| (&all[at], pages(&all[at]));
        let questions: Vec<(&Decision, &[Page])> = new.iter().map(one).collect();
        brings((&data.sheets, typical), &questions, asked.threads)
    };
    let said = answers(
        asked,
        ("runas", champion),
        (all.len(), asked.games),
        fits,
        question,
    )?;
    let class = Class::of(&data.sheets, champion);
    let ids: [Id; 3] = [
        &|runes, _| runes.first().copied().unwrap_or(0),
        &|runes, _| page(data, runes),
        &|_, spells| both(spells),
    ];
    let made = ids.map(|id| counted(all, asked.seed, |one| id(&one.runes, &one.spells)));
    let mut count = 0;
    for (&at, said) in &said {
        let (one, Some(said)) = (&all[at], said) else {
            continue;
        };
        let worth = [
            said.keystones.clone(),
            Vec::new(),
            said.spells
                .iter()
                .map(|(spells, value)| (both(spells), *value))
                .collect(),
        ];
        count += 1;
        let half = hidden(one.key(), asked.seed);
        let lists = [&mut out.keystones, &mut out.pages, &mut out.spells];
        for (((list, id), made), worth) in lists.into_iter().zip(ids).zip(&made).zip(worth) {
            let Some(usual) = made.usual(one.lane(), BEFORE, half, |_| true) else {
                continue;
            };
            let best = id(&said.page.runes, &said.page.spells);
            let three = [id(&one.runes, &one.spells), best, usual];
            list.push(teller.brought(one, class, made, three, worth));
        }
    }
    Ok(count)
}

pub fn brought(
    folder: &Path,
    asked: &Asked,
    known: (&Data, &Typical),
    teller: &mut Teller,
) -> Result<Brought, String> {
    let mut out = Brought::default();
    if asked.games == 0 {
        return Ok(out);
    }
    let pages = pages(folder, asked, known)?;
    for file in champions(folder, asked.champion.as_deref())? {
        let begun = Instant::now();
        let (champion, all) = (name(&file), decisions(&file)?);
        let pages = pages.get(champion).map_or(&[][..], Vec::as_slice);
        let count = of_champion((champion, &all, pages), asked, known, (teller, &mut out))?;
        eprintln!(
            "{champion}: {count} matches, {:.0} s",
            begun.elapsed().as_secs_f64()
        );
    }
    Ok(out)
}
