//! `coach facts`: the simulator against matches that were played.

use std::path::Path;

use advisor::{Deadly, DEADLY_AT};
use coach::facts::{
    compare, deadly, pace, replays, sample, Comparison, Group, Pace, Played, Replay, Tier,
};
use coach::tune::model;
use coach::Typical;
use combat::Tuning;
use serde::Serialize;

use super::load::{data, root, typical, Data};
use super::options::{options, Options};

/// Matches fought again unless told otherwise: enough for each figure to stand still, in seconds.
pub const MATCHES: usize = 200;
/// Champions shown; the file has them all.
const SHOWN: usize = 12;

/// The matches asked for, all told or only those of a rank.
pub fn read(file: &str, asked: &Options) -> Result<Vec<Played>, String> {
    let (mut all, there) = sample(Path::new(file), asked.matches, asked.seed)?;
    println!("{} of {there} matches read", all.len());
    if let Some(tier) = asked.tier {
        all.retain(|one| Tier::of(&one.tier) == Some(tier));
        println!("{} of them from {}", all.len(), tier.name());
    }
    Ok(all)
}

pub fn load(
    file: &str,
    asked: &Options,
    (data, table): (&Data, &Typical),
) -> Result<Vec<Replay>, String> {
    let all = read(file, asked)?;
    let (good, mut bad) = replays(&data.sheets, table, &all, asked.threads);
    println!("{} fought again", good.len());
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

fn show_pace(pace: &Pace, usual: Option<Deadly>) {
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
    println!("\n| chance of dying | lane trade | encounter | team fight |");
    println!("|---|---|---|---|");
    println!("| these ten | {lane:.3} | {encounter:.3} | {team:.3} |");
    for (at, minute) in DEADLY_AT.iter().enumerate() {
        let Some([lane, encounter, team]) = usual.map(|usual| usual.map(|scene| scene[at])) else {
            continue;
        };
        println!("| the usual ones at {minute} | {lane:.3} | {encounter:.3} | {team:.3} |");
    }
}

/// What is kept for the audit: champions and figures, nothing of who played or when.
#[derive(Serialize)]
struct Kept<'a> {
    knobs: Vec<(String, f64)>,
    #[serde(flatten)]
    found: &'a Comparison,
    pace: Pace,
}

pub fn run(file: &str, args: &[String]) -> Result<(), String> {
    let asked = options(args, Options::of(Some(MATCHES)), &[])?;
    let data = data()?;
    let table = typical(&data)?;
    let replays = load(file, &asked, (&data, &table))?;
    let found = compare(&replays, &Tuning::default(), asked.threads);
    show(&found);
    let pace = pace(&replays, &Tuning::default(), asked.threads);
    show_pace(&pace, deadly(&data.sheets, &table, asked.threads));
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
