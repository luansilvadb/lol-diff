//! `coach often`: how often each kind of fight happens in real matches.

use std::path::Path;

use coach::facts::often::{by_kill, caught, likelihood, totals};
use coach::facts::Played;

use super::load::{data, read, typical};

const LANES: [&str; 5] = ["top", "jungle", "middle", "bottom", "support"];

fn cell(value: Option<f64>) -> String {
    value.map_or("-".to_string(), |value| format!("{value:.2}"))
}

pub fn run(file: &str) -> Result<(), String> {
    let all: Vec<Played> = read(Path::new(file))?;
    let data = data()?;
    let table = typical(&data)?;
    let found = totals(&data.sheets, &table, &all).ok_or("no match of two teams of five")?;
    println!(
        "{} matches; {:.3} deaths a minute for each player",
        found.matches, found.deaths
    );
    println!(
        "kills grow with the length of a match to the power of {:.2}",
        found.steady
    );
    let [start, more] = found.company;
    println!("helpers in each kill: {start:.2} at first and {more:.3} more each minute");
    println!("\n| lane | deaths a minute | helpers in its fights |\n|---|---|---|");
    for ((lane, deaths), company) in LANES.iter().zip(found.lane_deaths).zip(found.lane_company) {
        println!("| {lane} | {deaths:.3} | {company:.2} |");
    }
    let told = by_kill(&data.sheets, &table, &all);
    if told.is_empty() {
        println!("\nThis file does not tell its kills one by one: nothing more can be said.");
        return Ok(());
    }
    println!("\nDeaths a minute, kill by kill");
    println!("| lane | from minute | in lane | encounters | team fights | people a side | encounters: 1x1, 1x2, 2x1, 2x2 | one against one |");
    println!("|---|---|---|---|---|---|---|---|");
    for row in told.iter().filter(|row| row.played > 0.0) {
        let [lane, encounter, team] = row.deaths;
        println!(
            "| {} | {:.0} | {lane:.3} | {encounter:.3} | {team:.3} | {} | {} | {} |",
            row.lane.to_lowercase(),
            row.from,
            cell(row.size),
            row.met.map_or("-".to_string(), |met| met
                .map(|part| format!("{part:.2}"))
                .join(", ")),
            cell(row.duels)
        );
    }
    let caught = caught(&data.sheets, &table, &all);
    println!(
        "\n{} caught alone: how likely the one who did it was (nothing known: -1.609)",
        caught.len()
    );
    println!(
        "| an enemy who beats me by this many seconds more is e times as likely | |\n|---|---|"
    );
    for seconds in [5.0, 8.0, 12.0, 16.0, 20.0, 30.0, 60.0] {
        println!("| {seconds:.0} | {:.3} |", likelihood(&caught, seconds));
    }
    Ok(())
}
