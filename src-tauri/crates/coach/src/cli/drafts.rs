//! `coach drafts`: what the notes of a draft say of matches really played.

use std::path::Path;

use coach::draft::{guesses, prove, Guess, Played, Proof};

use super::draft::table;
use super::load::{data, root, threads, typical, write};

const LANES: [&str; 5] = ["top", "jungle", "middle", "bottom", "support"];

/// One match a line.
fn matches(file: &str) -> Result<Vec<Played>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let lines = text.lines().filter(|line| !line.trim().is_empty());
    let read = |line: &str| serde_json::from_str(line).map_err(|e| format!("{file}: {e}"));
    lines.map(read).collect()
}

/// What another engine says of the same matches, one a line: by how much side 0 is ahead in the
/// match, and then in each lane.
fn other(file: &str) -> Result<Vec<Guess>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let read = |line: &str| {
        let numbers = line.split(',').map(|one| one.trim().parse::<f64>());
        let numbers: Vec<f64> = numbers.collect::<Result<_, _>>().ok()?;
        let [whole, lanes @ ..] = <[f64; 6]>::try_from(numbers).ok()?;
        Some(Guess { whole, lanes })
    };
    let bad = || format!("{file}: not six numbers a line");
    text.lines()
        .map(|line| read(line).ok_or_else(bad))
        .collect()
}

fn show(name: &str, proof: &Proof) {
    let told = |score: &coach::clashes::Score| {
        format!("{:.1}% ±{:.1}", 100.0 * score.mean, 100.0 * score.doubt)
    };
    println!("\n{name}, {} matches", proof.won.count);
    println!("who won: {}", told(&proof.won));
    for (lane, score) in LANES.iter().zip(&proof.ahead) {
        println!("more gold at 14, {lane}: {}", told(score));
    }
    println!("| said | happened | matches |\n|---|---|---|");
    for bin in &proof.curve {
        let happened = told(&bin.happened);
        println!(
            "| {:.1}% | {happened} | {} |",
            100.0 * bin.said,
            bin.happened.count
        );
    }
}

pub fn run(file: &str, args: &[String]) -> Result<(), String> {
    let mut beside = None;
    let mut tuning = false;
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        match arg.as_str() {
            "--beside" => beside = Some(left.next().ok_or("--beside needs a file")?),
            "--tuning" => tuning = true,
            other => return Err(format!("{other}: not an option of this command")),
        }
    }
    let played = matches(file)?;
    let data = data()?;
    let table = table(&data, &typical(&data)?)?;
    let said = guesses(&table, &played, threads(6));
    let mut all = vec![("the pairs of the simulator", said)];
    if let Some(file) = beside {
        let other = other(file)?;
        if other.len() != played.len() {
            return Err(format!(
                "{file}: {} lines for {} matches",
                other.len(),
                played.len()
            ));
        }
        all.push(("the other one", other.into_iter().map(Some).collect()));
    }
    let mut kept = serde_json::Map::new();
    for (name, said) in all {
        let known = said.into_iter().zip(&played).enumerate();
        let known = known.filter_map(|(at, (guess, one))| Some((at, (guess?, one))));
        let (tried, judged): (Vec<_>, Vec<_>) = known.partition(|(at, _)| at % 2 == 0);
        let [tried, judged] =
            [tried, judged].map(|half| half.into_iter().map(|(_, one)| one).collect::<Vec<_>>());
        let proof = prove(&tried, if tuning { &tried } else { &judged });
        show(name, &proof);
        kept.insert(
            name.to_string(),
            serde_json::to_value(&proof).map_err(|e| e.to_string())?,
        );
    }
    let path = root().join("target/auditoria/drafts.json");
    if !tuning {
        write(Path::new(&path), &kept)?;
    }
    Ok(())
}
