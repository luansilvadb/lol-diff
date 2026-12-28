//! Asks what to bring to the matches of each champion, once a match, a batch at a time: all of them,
//! unless one of the two sides of the question will never have enough.

use std::path::Path;
use std::time::Instant;

use coach::follow::{
    brings, champions, decisions, drawn, name, worth_asking, Bringing, Brought, Decision, Pages,
    Teller, Told,
};
use coach::matches::Class;
use coach::{Lane, Typical};

use super::asked::Asked;
use super::kept::Kept;
use super::looked::looked;
use super::telling::{whole, Champion};
use crate::cli::load::Data;

/// Matches asked about before looking again at whether more are needed.
const BATCH: usize = 150;

/// Against and with the engine, by lane, among the matches of one champion.
fn sides(lanes: &[(Lane, Pages)], keystones: &[Told]) -> Vec<[usize; 2]> {
    let of = |lane: Lane| {
        let mut out = [0; 2];
        let there = keystones
            .iter()
            .filter(|one| one.spot.lane == lane as usize);
        there
            .filter_map(Told::sided)
            .for_each(|with| out[usize::from(with)] += 1);
        out
    };
    lanes.iter().map(|(lane, _)| of(*lane)).collect()
}

fn of_champion(
    (champion, all, lanes): (&str, &[Decision], &[(Lane, Pages)]),
    asked: &Asked,
    (data, typical): (&Data, &Typical),
    (teller, out): (&mut Teller, &mut Brought),
) -> Result<usize, String> {
    let of = |lane: Lane| lanes.iter().find(|(other, _)| *other == lane);
    let mut order = drawn(all.len(), all.len(), asked.seed);
    order.retain(|&at| whole(&all[at]) && of(all[at].lane()).is_some());
    let none = Pages::default();
    let question = |new: &[usize]| -> Vec<Option<Bringing>> {
        let pages = |one: &Decision| of(one.lane()).map_or(&none, |(_, pages)| pages);
        let questions = new.iter().map(|&at| (&all[at], pages(&all[at])));
        brings(
            (&data.sheets, typical),
            &questions.collect::<Vec<_>>(),
            asked.threads,
        )
    };
    let class = Class::of(&data.sheets, champion);
    let about = Champion::new(data, all, asked.seed, class);
    let mut kept: Kept<Bringing> = Kept::open(asked, ("runas-valor", champion))?;
    let (had, new): (Vec<usize>, Vec<usize>) =
        order.iter().partition(|&at| kept.all.contains_key(at));
    let mine = out.keystones.len();
    let mut count = 0;
    let mut tell = |places: &[usize], kept: &Kept<Bringing>, out: &mut Brought| {
        for &at in places {
            if let Some(Some(said)) = kept.all.get(&at) {
                about.tell(at, said, teller, out);
            }
        }
        count += places.len();
        count
    };
    let mut done = tell(&had, &kept, out);
    let in_all = order.len().min(asked.games);
    for batch in new.chunks(BATCH) {
        if !worth_asking(sides(lanes, &out.keystones[mine..]), done, in_all) {
            break;
        }
        let batch = &batch[..batch.len().min(in_all - done)];
        kept.ask(batch, question)?;
        done = tell(batch, &kept, out);
    }
    Ok(done)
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
    let pages = looked(folder, asked, known)?;
    for file in champions(folder, asked.champion.as_deref())? {
        let begun = Instant::now();
        let (champion, all) = (name(&file), decisions(&file)?);
        let lanes = pages.get(champion).map_or(&[][..], Vec::as_slice);
        let count = of_champion((champion, &all, lanes), asked, known, (teller, &mut out))?;
        eprintln!(
            "{champion}: {count} matches, {:.0} s",
            begun.elapsed().as_secs_f64()
        );
    }
    Ok(out)
}
