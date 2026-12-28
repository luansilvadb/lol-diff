//! Asks about the purchases of each champion, and puts them together with what became of them.

use std::path::Path;
use std::time::Instant;

use advisor::Catalog;
use coach::follow::{
    ask, champions, decisions, hidden, name, open_to, Decision, Duels, Made, Teller, Told, Weighed,
};
use coach::matches::Class;
use coach::Typical;

use super::asked::Asked;
use super::kept::answers;
use crate::cli::load::Data;

fn of_champion(
    (champion, all): (&str, &[Decision]),
    asked: &Asked,
    (data, typical, catalog): (&Data, &Typical, &Catalog),
    [teller, whole]: [&mut Teller; 2],
) -> Result<[Vec<Told>; 2], String> {
    let made = Made::of(all, asked.seed);
    let usual = |one: &Decision| {
        let half = hidden(one.key(), asked.seed);
        made.usual(one.lane(), one.slot, half, |id| open_to(catalog, one, id))
    };
    let duels = Duels::default();
    let question = |new: &[usize]| -> Vec<Option<Weighed>> {
        let question = |&at: &usize| {
            let one = &all[at];
            (one, usual(one).into_iter().chain([one.pick]).collect())
        };
        let questions: Vec<(&Decision, Vec<u32>)> = new.iter().map(question).collect();
        ask((&data.sheets, typical), &questions, &duels, asked.threads)
    };
    let count = (all.len(), asked.each);
    let said = answers(asked, ("itens", champion), count, |_| true, question)?;
    let class = Class::of(&data.sheets, champion);
    let told = said.iter().filter_map(|(&at, said)| {
        let one = &all[at];
        teller.told((one, usual(one)?), class, &made, said.as_ref()?)
    });
    let told = told.collect();
    let every = all.iter().map(|one| whole.bought(one, class, &made));
    Ok([told, every.collect()])
}

/// Everything asked about purchases, a champion after the other, and then every purchase there is,
/// asked about or not: who won needs no engine.
pub fn purchases(
    folder: &Path,
    asked: &Asked,
    (data, typical): (&Data, &Typical),
    teller: &mut Teller,
) -> Result<[Vec<Told>; 2], String> {
    let catalog = Catalog::new(&data.sheets.items().cloned().collect::<Vec<_>>());
    // Matches numbered apart, so that nothing of those asked about moves.
    let mut whole = Teller::new(teller.strength, teller.seed);
    let (mut out, mut every) = (Vec::new(), Vec::new());
    for file in champions(folder, asked.champion.as_deref())? {
        let begun = Instant::now();
        let (champion, all) = (name(&file), decisions(&file)?);
        let tellers = [&mut *teller, &mut whole];
        let [told, bought] =
            of_champion((champion, &all), asked, (data, typical, &catalog), tellers)?;
        let spent = begun.elapsed().as_secs_f64();
        eprintln!("{champion}: {} purchases, {spent:.0} s", told.len());
        out.extend(told);
        every.extend(bought);
    }
    Ok([out, every])
}
