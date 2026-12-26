//! The tables of `coach matches`.

use coach::clashes::Score;
use coach::matches::{Later, Verdict, PIECES};

use super::report::{Half, Report};

fn told(score: &Score) -> String {
    format!("{:+.2} ±{:.2}", score.mean, score.doubt)
}

fn row(cells: &[String]) {
    println!("| {} |", cells.join(" | "));
}

fn head(cells: &[&str]) {
    row(&cells
        .iter()
        .map(|cell| cell.to_string())
        .collect::<Vec<_>>());
    row(&cells.iter().map(|_| "---".to_string()).collect::<Vec<_>>());
}

fn verdict(half: &str, all: &Verdict) {
    println!(
        "\n{half}, {}: matches won in a hundred for each second",
        all.equal.name()
    );
    let [defense, damage, effects] = PIECES;
    let columns = [
        "bags",
        "bags",
        "whole bag",
        "as counted",
        "apart, s",
        "in the lane",
    ];
    head(&[&columns[..], &[defense, damage, effects]].concat());
    for line in &all.lines {
        let [defense, damage, effects] = line.parts.each_ref().map(told);
        row(&[
            line.name.clone(),
            line.bags.to_string(),
            told(&line.team),
            told(&line.counted),
            format!("{:.1}", line.apart),
            told(&line.duel),
            defense,
            damage,
            effects,
        ]);
    }
    println!("\n1000 gold of plain numbers in a bag of the same price: matches won, and seconds");
    head(&["bags", defense, "seconds", "as counted", damage, "seconds"]);
    for gold in &all.gold {
        let [won, paid] = gold.points.each_ref().map(told);
        let [slow, quick] = gold.seconds.map(|seconds| format!("{seconds:.2}"));
        let counted = format!("{:.2}", gold.defense_counted);
        row(&[gold.name.clone(), won, slow, counted, paid, quick]);
    }
}

fn later(half: &str, all: &[Later]) {
    println!(
        "\n{half}, what was bought after the first look, with everything equal that was there then"
    );
    let [defense, damage, effects] = PIECES;
    head(&["bought", "now too", defense, damage, effects]);
    for one in all {
        let [defense, damage, effects] = one.parts.each_ref().map(told);
        let when = format!("{} to {}", one.from, one.to);
        let now = match one.equal {
            coach::matches::Equal::Purse => "the price",
            coach::matches::Equal::Fight => "price, gold, lead and the rest of the fight",
        };
        row(&[when, now.to_string(), defense, damage, effects]);
    }
}

fn half(name: &str, half: &Half) {
    println!("\n# {name}: {} bags", half.bags);
    half.verdicts.iter().for_each(|one| verdict(name, one));
    later(name, &half.later);
}

pub fn report(all: &Report) {
    half("the half to fit to", &all.fit);
    half("the hidden half", &all.hidden);
    println!("\nHow much of who wins in the hidden half the value foretells, in millionths");
    head(&[
        "held equal",
        "as the simulator says it",
        "as the engine counts it",
        "more",
    ]);
    for (equal, one) in &all.foretold {
        let cell = |score: &Score| format!("{:+.0} ±{:.0}", score.mean, score.doubt);
        let [said, counted, more] = [&one.said, &one.counted, &one.more].map(cell);
        row(&[equal.name().to_string(), said, counted, more]);
    }
    println!("\nSeconds of raw defense that are counted for each one, to win as much as the rest of the bag");
    head(&[
        "held equal",
        "the half to fit to",
        "the hidden half",
        "both",
    ]);
    for (equal, shares) in &all.defense {
        let cell = |one: &Option<Score>| one.as_ref().map_or("no telling".to_string(), told);
        let [fit, hidden, both] = shares.each_ref().map(cell);
        row(&[equal.name().to_string(), fit, hidden, both]);
    }
}
