//! `--whole`: how often the short account goes for what the whole search goes for.

use std::path::{Path, PathBuf};
use std::time::Instant;

use coach::follow::{answered, ask, champions, decisions, drawn, name, Decision, Duels};
use coach::Typical;

use super::asked::Asked;
use super::kept::folder;
use crate::cli::load::{read, write, Data};

/// A decision asked in full: the champion, its place in the file, and what was answered.
type Kept = (String, usize, Option<u32>);

fn path() -> PathBuf {
    folder().join("inteira.json")
}

/// So many decisions, one after the other from each file until there are enough.
pub(super) fn some(
    from: &Path,
    asked: &Asked,
    count: usize,
) -> Result<Vec<(String, usize, Decision)>, String> {
    let files = champions(from, asked.champion.as_deref())?;
    let each = count.div_ceil(files.len());
    let mut out = Vec::new();
    for file in &files {
        let all = decisions(file)?;
        for at in drawn(all.len(), each, asked.seed) {
            out.push((name(file).to_string(), at, all[at].clone()));
        }
    }
    let step = out.len() as f64 / count as f64;
    let kept = (0..count).filter_map(|n| out.get((n as f64 * step) as usize).cloned());
    Ok(kept.collect())
}

pub fn run(
    from: &Path,
    asked: &Asked,
    count: usize,
    (data, typical): (&Data, &Typical),
) -> Result<[usize; 2], String> {
    let some = some(from, asked, count)?;
    let ones: Vec<&Decision> = some.iter().map(|(.., one)| one).collect();
    let known = (&data.sheets, typical);
    let whole: Vec<Kept> = if asked.kept && path().exists() {
        read(&path())?
    } else {
        let begun = Instant::now();
        let told = answered(known, &ones, asked.threads);
        println!(
            "{} asked in full in {:.0} s",
            told.len(),
            begun.elapsed().as_secs_f64()
        );
        let told = some.iter().zip(told);
        let told = told
            .map(|((name, at, _), id)| (name.clone(), *at, id))
            .collect();
        write(&path(), &told)?;
        told
    };
    let begun = Instant::now();
    let short = ask(
        known,
        &ones
            .iter()
            .map(|&one| (one, Vec::new()))
            .collect::<Vec<_>>(),
        &Duels::default(),
        asked.threads,
    );
    let spent = begun.elapsed().as_secs_f64() * asked.threads as f64 / ones.len() as f64;
    let (mut same, mut near, mut lost, mut all, mut choices) = (0, 0, 0.0, 0, 0);
    for (short, (_, _, whole)) in short.iter().zip(&whole) {
        let (Some(short), Some(whole)) = (short, whole) else {
            continue;
        };
        all += 1;
        choices += short.choices;
        same += usize::from(short.best == Some(*whole));
        let of = |id: Option<u32>| {
            short
                .close
                .iter()
                .find(|one| Some(one.0) == id)
                .map(|one| one.1)
        };
        near += usize::from(of(Some(*whole)).is_some());
        if let (Some(best), Some(other)) = (of(short.best), of(Some(*whole))) {
            lost += (best - other) / best.abs().max(1e-9);
        }
    }
    println!(
        "{all} decisions: the same item in {same}, among the closest in {near}, {:.1}% behind there; {:.1} to choose from; {:.0} ms each on a thread",
        100.0 * lost / near.max(1) as f64,
        choices as f64 / all.max(1) as f64,
        1000.0 * spent
    );
    Ok([all, same])
}
