//! `coach facts`: the simulator against matches that were played.

use std::path::Path;

use coach::facts::{compare, pace, replays, Comparison, Group, Pace, Played, Replay};
use coach::tune::model;
use combat::Tuning;
use serde::Serialize;

use super::load::{data, read, root, typical};

/// As many as the table is made with, for the same reason: see `typical`.
pub const THREADS: usize = 12;
/// Champions shown; the file has them all.
const SHOWN: usize = 12;

pub fn load(file: &str) -> Result<Vec<Replay>, String> {
    let all: Vec<Played> = read(Path::new(file))?;
    let data = data()?;
    let table = typical(&data)?;
    let (good, mut bad) = replays(&data.sheets, &table, &all, THREADS);
    println!("{} matches read, {} fought again", all.len(), good.len());
    bad.sort_unstable();
    for same in bad.chunk_by(|a, b| a == b) {
        println!("  {} left out: {}", same.len(), same[0]);
    }
    if good.is_empty() {
        return Err("no match to learn from".to_string());
    }
    Ok(good)
}

fn percent(value: Option<f64>) -> String {
    value.map_or("-".to_string(), |v| format!("{:.1}", v * 100.0))
}

fn groups(title: &str, all: &[Group]) {
    println!("\n| {title} | players | dealt, simulated | real | taken, simulated | real | deaths, simulated | real |");
    println!("|---|---|---|---|---|---|---|---|");
    for one in all {
        let pairs = one.simulated.iter().zip(&one.real);
        let cells: Vec<String> = pairs
            .map(|(a, b)| format!("{} | {}", percent(*a), percent(*b)))
            .collect();
        println!("| {} | {} | {} |", one.name, one.players, cells.join(" | "));
    }
}

/// The simulator next to the guesses, measure by measure.
pub fn rows(found: &Comparison) {
    println!("\nMean error of each player's share of the team, in points of 100");
    println!("| measure | simulator | same for everyone | average of the lane | luck alone | beats both | spread, simulated | real |");
    println!("|---|---|---|---|---|---|---|---|");
    for row in &found.rows {
        let beats = row.simulator < row.even.min(row.lane);
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            row.measure,
            percent(Some(row.simulator)),
            percent(Some(row.even)),
            percent(Some(row.lane)),
            percent(row.luck),
            if beats { "yes" } else { "no" },
            percent(Some(row.spread[0])),
            percent(Some(row.spread[1])),
        );
    }
}

fn show(found: &Comparison) {
    rows(found);
    println!(
        "\n{}% of the damage taken came from no champion: junglers are left out of that measure.",
        percent(Some(found.elsewhere))
    );
    groups("lane", &found.lanes);
    groups("stands", &found.profiles);
    let most = found.champions.len().min(SHOWN);
    groups("farthest from the real ones", &found.champions[..most]);
}

fn show_pace(pace: &Pace) {
    println!("\n| each minute | deaths, simulated | real | damage dealt, simulated | real |");
    println!("|---|---|---|---|---|");
    for lane in &pace.lanes {
        let ([deaths, died], [damage, dealt]) = (lane.deaths, lane.damage);
        println!(
            "| {} | {deaths:.3} | {died:.3} | {damage:.0} | {dealt:.0} |",
            lane.lane
        );
    }
    let [lane, encounter, team] = pace.deadly;
    println!("chance of dying in a lane trade {lane:.3}, an encounter {encounter:.3}, a team fight {team:.3}");
}

/// What is kept for the audit: champions and figures, nothing of who played or when.
#[derive(Serialize)]
struct Kept<'a> {
    knobs: Vec<(String, f64)>,
    #[serde(flatten)]
    found: &'a Comparison,
    pace: Pace,
}

pub fn run(file: &str) -> Result<(), String> {
    let replays = load(file)?;
    let found = compare(&replays, &Tuning::default(), THREADS);
    show(&found);
    let pace = pace(&replays, &Tuning::default(), THREADS);
    show_pace(&pace);
    let knobs = model().into_iter().map(|knob| (knob.name, knob.start));
    let kept = Kept {
        knobs: knobs.collect(),
        found: &found,
        pace,
    };
    let path = root().join("target/auditoria/fatos.json");
    super::load::write(&path, &kept)?;
    println!("\nall champions in target/auditoria/fatos.json");
    Ok(())
}
