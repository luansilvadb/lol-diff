//! `coach fights --channels`: what a point of the simulator is worth in real life, by where it
//! comes from.

use coach::clashes::{parted, yields, Reading, Score, Yields};
use coach::Typical;
use combat::Tuning;
use fighters::Sheets;

use super::show::told;
use crate::cli::load::{root, write};

fn cell(score: &Score) -> String {
    format!("{:+.2} ±{:.2}", score.mean, score.doubt)
}

fn table(kind: &Yields) {
    println!("\n{}: {} fights", kind.name, kind.fights);
    println!("| | moves a fight by | goes with the rest | gives | beside every other |");
    println!("|---|---|---|---|---|");
    println!("| the whole margin | | | {} | |", cell(&kind.whole));
    println!(
        "| damage to one, and lasting | | | | {} |",
        cell(&kind.core)
    );
    for one in &kind.channels {
        println!(
            "| {} | {:.3} | {:+.2} | {} | {} |",
            one.name,
            one.moves,
            one.with_rest,
            cell(&one.gives),
            cell(&one.beside_all)
        );
    }
}

pub fn run(data: (&Sheets, &Typical), reading: &Reading, matches: usize) -> Result<(), String> {
    let (all, read) = parted(data, reading, &Tuning::default())?;
    told(&read, all.len(), matches);
    println!(
        "\nWhat a simulated death gives in real fights, gold, levels and numbers being known,"
    );
    println!(
        "in logits, by what it comes from. A simulator that is right gets as much from each as"
    );
    println!("from the whole margin; 0 is nothing of it seen in who wins. In deaths a pair.");
    let found = yields(&all);
    found.iter().for_each(table);
    write(&root().join("target/auditoria/lutas-canais.json"), &found)
}
