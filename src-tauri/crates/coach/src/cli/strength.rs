//! `coach strength`: counts how strong each champion is in the matches of a file.

use std::path::Path;
use std::time::Instant;

use coach::draft::measure::{measure, Choice, Confirmed, Kept};
use coach::draft::Strength;

use super::drafts::{matches, show, told};
use super::load::{damage_types, threads, write};
use super::names::LANES;
use super::options::{options, Options};

fn show_choice(choice: &Choice) {
    println!(
        "a match weighs half as much in {} patches",
        choice.half_life
    );
    println!(
        "matches of nothing each champion starts with: {} for wins, {} for gold",
        choice.wins, choice.gold
    );
    println!("and each two who meet, by lane: {:?}", choice.pairs);
}

fn show_confirmed(confirmed: &[Confirmed; 5]) {
    println!("\nwho faces whom, in the hidden half: how much closer the guess comes, in squares");
    println!("| lane | gold | wins | kept |\n|---|---|---|---|");
    for (lane, one) in LANES.iter().zip(confirmed) {
        let kept = match one.kept() {
            Kept { wins: true, .. } => "gold and wins",
            Kept { gold: true, .. } => "gold",
            _ => "nothing",
        };
        let [gold, wins] = [one.gold, one.wins].map(told);
        println!("| {lane} | {gold} | {wins} | {kept} |");
    }
}

fn show_table(table: &Strength) {
    let matches: u32 = table.patches.iter().map(|(_, matches)| matches).sum();
    println!("\nthe table, of {matches} matches");
    let [physical, magic] = [table.physical, table.magic].map(|one| told(one.wins));
    println!("a team that deals only physical damage: {physical}, only magic: {magic}");
    println!("| lane | champions | pairs | wins for 100 gold | for 100 left over |");
    println!("|---|---|---|---|---|");
    for (name, lane) in LANES.iter().zip(&table.lanes) {
        let count = lane.champions.len();
        let pairs = lane.pairs.as_ref().map(|pairs| {
            let met: usize = pairs.met.values().map(|others| others.len()).sum();
            (met, pairs.worth.map(told))
        });
        let (met, worth) = pairs.unwrap_or_default();
        let worth = worth.unwrap_or_default();
        println!(
            "| {name} | {count} | {met} | {} | {worth} |",
            told(lane.lead)
        );
    }
}

pub fn run(file: &str, output: &str, args: &[String]) -> Result<(), String> {
    let usual = Options {
        threads: threads(6),
        ..Options::of(None)
    };
    let options = options(args, usual, &[])?;
    let played = matches(file)?;
    let types = damage_types()?;
    let damage = |id: &str| types.get(id).copied();
    let begun = Instant::now();
    let made = measure(&played, &damage, options.seed, options.threads);
    write(Path::new(output), &made.table)?;
    show_choice(&made.choice);
    show_confirmed(&made.confirmed);
    show(&made.proof);
    show_table(&made.table);
    println!("\nmade in {:.0} s", begun.elapsed().as_secs_f64());
    Ok(())
}
