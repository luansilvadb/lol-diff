//! `coach drafts`: what the table of strength says of matches it was not made from.

use coach::draft::measure::{first_side, prove, Guessed, Played, Proof};
use coach::draft::Measured;

use super::load::{damage_types, strength};
use super::names::LANES;

/// One match a line.
pub fn matches(file: &str) -> Result<Vec<Played>, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let lines = text.lines().filter(|line| !line.trim().is_empty());
    let read = |line: &str| serde_json::from_str(line).map_err(|e| format!("{file}: {e}"));
    lines.map(read).collect()
}

pub fn told(one: Measured) -> String {
    format!("{:.2} ±{:.2}", one.worth, one.margin)
}

fn both(one: Guessed) -> String {
    let [whole, alone] = [one.whole, one.alone].map(told);
    format!("{whole}, and {alone} without who faces whom")
}

pub fn show(proof: &Proof) {
    println!("\n{} matches the table was not made from", proof.matches);
    println!("in 100, the team it prefers won {}", both(proof.won));
    println!(
        "knowing the side of the map too {}, and by that alone {}",
        told(proof.won_with_side),
        told(proof.side)
    );
    for (lane, ahead) in LANES.iter().zip(proof.ahead) {
        println!("who it prefers {lane} had more gold at 14: {}", both(ahead));
    }
    let mean = proof.ahead.iter().map(|one| one.whole.worth).sum::<f64>() / 5.0;
    println!("the five lanes together: {mean:.2}");
    println!("\nwins in 100 over the usual, of each pick given the other nine");
    println!("| said | happened | picks |\n|---|---|---|");
    for one in &proof.curve {
        println!(
            "| {:+.2} | {} | {} |",
            one.said,
            told(one.happened),
            one.picks
        );
    }
    println!("each one it said brought {}", told(proof.slope));
    println!("\n| | said | happened | times |\n|---|---|---|---|");
    let [physical, magic] = proof.one_type;
    let rows = [
        ("gold of those shown as counters", proof.counters),
        ("wins of a team with only physical damage", physical),
        ("wins of a team with only magic damage", magic),
    ];
    for (what, one) in rows {
        println!(
            "| {what} | {:+.2} | {} | {} |",
            one.said,
            told(one.happened),
            one.picks
        );
    }
}

pub fn run(file: &str) -> Result<(), String> {
    let played = matches(file)?;
    let types = damage_types()?;
    let judged: Vec<&Played> = played.iter().collect();
    let damage = |id: &str| types.get(id).copied();
    show(&prove(&strength()?, first_side(&judged), &judged, &damage));
    Ok(())
}
