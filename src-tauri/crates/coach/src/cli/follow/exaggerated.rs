//! The tables of what the engine says too much or too little of.

use coach::follow::{Excess, Excesses, Kind};

use super::show::{figure, head};

/// Rows of the longest lists.
const EXCESSES: usize = 25;

fn excess(title: &str, all: &[&Excess], name: &dyn Fn(&Excess) -> String) {
    if all.is_empty() {
        return;
    }
    println!("\n{title}");
    head("what | times taken | s a minute, by the engine | matches won more in 100 | too much by");
    for one in all {
        let wins = figure(&one.wins);
        println!(
            "| {} | {} | {:+.2} | {wins} | {:+.2} |",
            name(one),
            one.taken,
            one.said,
            one.over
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
    let things = all.things.iter();
    let most: Vec<&Excess> = things
        .clone()
        .filter(|one| one.over > 0.0)
        .take(EXCESSES)
        .collect();
    let least: Vec<&Excess> = things
        .rev()
        .filter(|one| one.over < 0.0)
        .take(EXCESSES)
        .collect();
    excess("Where the engine says too much", &most, &title);
    excess("Where it says too little", &least, &title);
    let kinds: Vec<&Excess> = all.kinds.iter().filter(|one| one.wins.known).collect();
    excess("By kind of effect", &kinds, &|one| {
        one.kinds.first().map_or("", |kind| kind.name()).to_string()
    });
    match all.by_kind + all.by_thing > 0.0 {
        true => println!(
            "of that, {:.0}% goes with the kind of effect and {:.0}% with each thing",
            100.0 * all.by_kind,
            100.0 * all.by_thing
        ),
        false => println!("none of it goes further than chance alone would"),
    }
}
