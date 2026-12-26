//! `coach pairs` and `coach draft`: the table of pairs, and what it says of one draft.

use std::path::PathBuf;
use std::time::Instant;

use coach::draft::{measure, Draft, DraftTable, Note, Taken};
use coach::{Seat, Typical};

use super::args::team;
use super::load::{data, read, root, threads, typical, write, Data};
use super::names::lane;

const SCENES: [&str; 3] = ["lane", "encounters", "team"];

/// The table already made, if it is of these builds; without one, it is made now and kept.
pub fn table(data: &Data, usual: &Typical) -> Result<DraftTable, String> {
    let named = std::env::var_os("LOLDIFF_DRAFT").map(PathBuf::from);
    let path = named.unwrap_or_else(|| root().join("target/typical/draft.json"));
    if path.exists() {
        return read(&path);
    }
    eprintln!("no table at {}: making it", path.display());
    let begun = Instant::now();
    let table = measure(&data.sheets, usual, threads(6));
    write(&path, &table)?;
    eprintln!("made in {:.0} s", begun.elapsed().as_secs_f64());
    Ok(table)
}

pub fn make(output: &str) -> Result<(), String> {
    let data = data()?;
    let table = measure(&data.sheets, &typical(&data)?, threads(6));
    write(&PathBuf::from(output), &table)
}

fn told(note: &Note) -> String {
    let scenes = SCENES.iter().zip(note.scenes);
    let scenes: Vec<String> = scenes
        .map(|(name, one)| format!("{name} {one:+.1}"))
        .collect();
    let mut parts: Vec<(f64, &str)> = note
        .parts
        .iter()
        .map(|part| (part.scenes.iter().sum(), part.champion.as_str()))
        .collect();
    parts.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    let parts = parts
        .iter()
        .take(3)
        .map(|(one, who)| format!("{who} {one:+.1}"));
    let parts: Vec<String> = parts.collect();
    format!(
        "{:+.1} ({}; {})",
        note.seconds,
        scenes.join(", "),
        parts.join(", ")
    )
}

pub fn run(place: &str, args: &[String]) -> Result<(), String> {
    let data = data()?;
    let mut draft = Draft {
        lane: lane(place).ok_or(format!("{place}: not a lane"))?,
        ..Draft::default()
    };
    let mut also = Vec::new();
    let seats = |text: &str| -> Result<Vec<Taken>, String> {
        let taken = |seat: Seat| {
            Some(Taken {
                champion: seat.champion?,
                lane: seat.lane,
            })
        };
        Ok(team(&data.sheets, text, 0.0)?
            .into_iter()
            .filter_map(taken)
            .collect())
    };
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        let mut value = || left.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--vs" => draft.enemies = seats(value()?)?,
            "--with" => draft.allies = seats(value()?)?,
            "--ban" => draft.banned = value()?.split(',').map(str::to_string).collect(),
            champion => also.push(champion.to_string()),
        }
    }
    let table = table(&data, &typical(&data)?)?;
    let begun = Instant::now();
    let notes = table.notes(&draft);
    let taken = begun.elapsed();
    for note in notes.iter().take(3).chain(notes.last()) {
        println!("{:<14} {}", note.champion, told(note));
    }
    for champion in also {
        let note = table
            .note(&draft, &champion)
            .ok_or(format!("{champion}: not known"))?;
        println!("{:<14} {}", note.champion, told(&note));
    }
    let certainty = notes.first().map_or(0.0, |note| note.certainty);
    println!(
        "{} picks in {taken:?}; {:.0}% known",
        notes.len(),
        100.0 * certainty
    );
    Ok(())
}
