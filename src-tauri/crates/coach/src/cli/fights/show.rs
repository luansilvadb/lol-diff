//! The tables of `coach fights`.

use coach::clashes::{calibration, Bin, Bout, Group, Judged, Model, Score, Told};

pub fn percent(score: &Score) -> String {
    format!("{:.1} ±{:.1}", score.mean * 100.0, score.doubt * 100.0)
}

pub fn told(told: &Told, fought: usize, matches: usize) {
    println!(
        "{matches} matches, {} fights read, {fought} fought again",
        told.read
    );
    for (why, count) in &told.left_out {
        println!("  {count} left out: {why}");
    }
    let mut unknown: Vec<(&u32, &usize)> = told.unknown.iter().collect();
    unknown.sort_by(|a, b| b.1.cmp(a.1));
    let first = unknown.iter().take(12);
    let first: Vec<String> = first.map(|(id, times)| format!("{id} ({times})")).collect();
    println!(
        "  items with no sheet, and how often held: {}",
        first.join(", ")
    );
}

pub fn table(all: &[Group]) {
    println!("\nFights guessed right, of 100");
    println!(
        "| fights | how many | more gold | simulator | gold, levels, numbers \
         | and the simulator | added |"
    );
    println!("|---|---|---|---|---|---|---|");
    for one in all {
        let right: Vec<String> = one.right.iter().map(percent).collect();
        let added = percent(&one.more_right);
        println!(
            "| {} | {} | {} | {added} |",
            one.name,
            one.fights,
            right.join(" | ")
        );
    }
}

pub fn surprise(all: &[Group]) {
    println!("\nMean surprise (0.693 is knowing nothing)");
    println!(
        "| fights | simulator | gold, levels, numbers | and the simulator | taken off by it |"
    );
    println!("|---|---|---|---|---|");
    for one in all {
        let loss: Vec<String> = one.loss.iter().map(|l| format!("{:.4}", l.mean)).collect();
        let Score { mean, doubt, .. } = one.gain;
        println!(
            "| {} | {} | {mean:.4} ±{doubt:.4} |",
            one.name,
            loss.join(" | ")
        );
    }
}

pub fn falls(all: &[Group]) {
    println!("\nPeople lost by the side that loses most and by the other");
    println!("| fights | simulated | real |");
    println!("|---|---|---|");
    for one in all {
        let ([a, b], [c, d]) = (one.falls, one.fell);
        println!("| {} | {a:.2} x {b:.2} | {c:.2} x {d:.2} |", one.name);
    }
}

pub fn calibrated(bouts: &[Bout], said: &[Judged]) {
    println!("\nWhen it says so many of 100, it happens so many times (and in how many fights)");
    println!("| simulator says | happens | gold, levels, numbers and simulator say | happens |");
    println!("|---|---|---|---|");
    let of = |model: Model| {
        let all = bouts.iter().zip(said);
        let all: Vec<_> = all.map(|(b, s)| (b.game, s.of(model), b.won())).collect();
        calibration(&all)
    };
    let [one, other] = [Model::Simulator, Model::Both].map(of);
    let cell = |bin: Option<&Bin>| {
        let told = |b: &Bin| {
            let happened = percent(&b.happened);
            format!("{:.0} | {happened} ({})", b.said * 100.0, b.happened.count)
        };
        bin.map_or("| ".to_string(), told)
    };
    for at in 0..one.len().max(other.len()) {
        println!("| {} | {} |", cell(one.get(at)), cell(other.get(at)));
    }
}
