//! The tables of what the engine says too much or too little of.

use coach::follow::{Excess, Excesses, Kind};

use super::show::{figure, head};

/// Rows of the longest lists.
const EXCESSES: usize = 25;

/// `answer` is what a row says where it holds; the kinds of effect are not marked.
fn excess(title: &str, all: &[&Excess], name: &dyn Fn(&Excess) -> String, answer: Option<&str>) {
    if all.is_empty() {
        return;
    }
    println!("\n{title}");
    let cells =
        "what | times taken | s a minute, by the engine | matches won more in 100 | too much by";
    match answer {
        Some(_) => head(&format!("{cells} | answer")),
        None => head(cells),
    }
    for one in all {
        let wins = figure(&one.wins);
        let told = answer.map(|answer| if one.holds { answer } else { "no answer" });
        println!(
            "| {} | {} | {:+.2} | {wins} | {:+.2} |{}",
            name(one),
            one.taken,
            one.said,
            one.over,
            told.map(|told| format!(" {told} |")).unwrap_or_default()
        );
    }
}

/// What is said too much and too little of, thing by thing and by kind of effect.
pub fn excesses(all: &Excesses, name: &dyn Fn(u32) -> String) {
    println!(
        "a second a minute is taken for {:.2} matches in 100",
        all.rate
    );
    let title = |one: &Excess| {
        let kinds: Vec<&str> = one.kinds.iter().map(|kind: &Kind| kind.name()).collect();
        match kinds.is_empty() {
            true => name(one.id),
            false => format!("{} ({})", name(one.id), kinds.join(", ")),
        }
    };
    println!("there is an answer only where it holds with all the things looked at counted");
    let [most, least] = [true, false].map(|too_much| all.listed(too_much, EXCESSES));
    let too = Some("too much");
    excess("Where the engine says too much", &most, &title, too);
    let too = Some("too little");
    excess("Where it says too little", &least, &title, too);
    let kinds: Vec<&Excess> = all.kinds.iter().filter(|one| one.wins.known).collect();
    let kind = |one: &Excess| one.kinds.first().map_or("", |kind| kind.name()).to_string();
    excess("By kind of effect", &kinds, &kind, None);
    match all.by_kind + all.by_thing > 0.0 {
        true => println!(
            "of that, {:.0}% goes with the kind of effect and {:.0}% with each thing",
            100.0 * all.by_kind,
            100.0 * all.by_thing
        ),
        false => println!("none of it goes further than chance alone would"),
    }
}
