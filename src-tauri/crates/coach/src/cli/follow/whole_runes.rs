//! `--whole` for what is brought to a match.

use std::path::Path;
use std::time::Instant;

use coach::follow::{brings, brought_in_full, pages_of, Decision, Duels, Page, Pages, Place};
use coach::Typical;

use super::asked::Asked;
use super::kept::folder;
use super::telling::both;
use super::whole::some;
use crate::cli::load::{read, write, Data};

/// How often both go for the same keystone, the same second tree with it, and the same spells.
pub fn run(
    from: &Path,
    asked: &Asked,
    count: usize,
    (data, typical): (&Data, &Typical),
) -> Result<[usize; 4], String> {
    let some = some(from, asked, count)?;
    let ones: Vec<&Decision> = some.iter().map(|(.., one)| one).collect();
    let (known, path) = ((&data.sheets, typical), folder().join("inteira-runas.json"));
    let begun = Instant::now();
    let whole: Vec<Option<Page>> = if asked.kept && path.exists() {
        read(&path)?
    } else {
        let told = brought_in_full(known, &ones, asked.threads);
        println!(
            "{} asked in full in {:.0} s",
            told.len(),
            begun.elapsed().as_secs_f64()
        );
        write(&path, &told)?;
        told
    };
    let place = |(name, _, one): &(String, usize, Decision)| -> Place {
        (name.clone(), one.lane(), Vec::new())
    };
    let places: Vec<Place> = some.iter().map(place).collect();
    let pages = pages_of(known, &places, asked.threads);
    let questions = ones.iter().zip(&pages);
    let questions: Vec<(&Decision, &Pages)> = questions.map(|(&one, pages)| (one, pages)).collect();
    let short = brings(known, &questions, &Duels::default(), asked.threads);
    let second = |page: &Page| {
        let rune = data
            .sheets
            .runes()
            .find(|rune| Some(&rune.id) == page.runes.get(4));
        rune.map(|rune| rune.tree)
    };
    let (mut all, mut same) = (0, [0; 3]);
    for (short, whole) in short.iter().zip(&whole) {
        let (Some(short), Some(whole)) = (short, whole) else {
            continue;
        };
        let short = &short.page;
        let keystone = short.runes.first() == whole.runes.first();
        all += 1;
        same[0] += usize::from(keystone);
        same[1] += usize::from(keystone && second(short) == second(whole));
        same[2] += usize::from(both(&short.spells) == both(&whole.spells));
    }
    let [keystone, page, spells] = same;
    println!("{all} matches: the same keystone in {keystone}, both trees in {page}, the spells in {spells}");
    Ok([all, keystone, page, spells])
}
