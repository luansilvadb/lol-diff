//! `coach worth`: what 1000 gold of each stat is worth, one champion a line.

use coach::{worth, Seat, Worth};

use super::args::parse;
use super::cases::words;
use super::load::{data, root, typical, write};
use super::names::Names;

const THREADS: usize = 12;

/// The champions and lanes of a file of `cases`, each once; or a list like `Kalista bot, Ekko`.
fn seats(text: &str) -> Vec<&str> {
    let lines = text.lines().filter(|line| !line.starts_with('#'));
    let asked = lines.flat_map(|line| match line.split_once('|') {
        Some((_, what)) => vec![what],
        None => line.split(',').collect(),
    });
    let who = asked.map(|what| what.split("--").next().unwrap_or(what).trim());
    who.filter(|who| !who.is_empty()).collect()
}

fn show(all: &[Worth]) {
    let Some(first) = all.first() else { return };
    let names: Vec<&str> = first.stats.iter().map(|s| s.stat.as_str()).collect();
    println!("Seconds that 1000 gold of each stat gives at minute 14: in a minute of the match (in a lane trade, an encounter, a team fight)");
    println!("| champion | fights a minute | {} |", names.join(" | "));
    println!("|---|---|{}", "---|".repeat(names.len()));
    for one in all {
        let cells = one.stats.iter().map(|s| {
            let [lane, encounter, team] = s.scenes;
            format!("{:.2} ({lane:.1} {encounter:.1} {team:.1})", s.total)
        });
        let cells: Vec<String> = cells.collect();
        let often = one.often.map(|often| format!("{often:.2}")).join(" ");
        let who = format!("{} {}", one.champion, one.lane.to_lowercase());
        println!("| {who} | {often} | {} |", cells.join(" | "));
    }
}

pub fn run(what: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(what).unwrap_or_else(|_| what.to_string());
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let mut all: Vec<Seat> = Vec::new();
    for line in seats(&text) {
        let me = parse(&data.sheets, &names, &words(line))?.known.me;
        if !all.contains(&me) {
            all.push(me);
        }
    }
    let table = typical(&data)?;
    let found = worth(&data.sheets, &table, &all, THREADS);
    show(&found);
    write(&root().join("target/auditoria/valor.json"), &found)
}
