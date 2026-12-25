//! `coach fights --where`: what the simulator makes too much and too little of.

use coach::clashes::{Place, Thing};

use super::show::percent;
use crate::cli::names::Names;

/// How many of each end are shown.
const SHOWN: usize = 15;

fn rows(all: &[&Place], names: &Names) {
    for one in all {
        let name = match &one.thing {
            Thing::Item(id) => names.item(*id),
            Thing::Champion(name) | Thing::Class(name) => name.clone(),
        };
        let told = [&one.real, &one.simulated, &one.off]
            .map(percent)
            .join(" | ");
        let next = [&one.in_lane, &one.in_hand].map(|s| s.as_ref().map_or("-".into(), percent));
        println!(
            "| {name} | {} | {told} | {} |",
            one.off.count,
            next.join(" | ")
        );
    }
}

pub fn show(all: &[Place], names: &Names) {
    println!("\nHow often the only side that has it comes out ahead, of 100, over what gold,");
    println!("levels and numbers say. Off: real less simulated; below 0, the simulator makes too");
    println!("much of it. In lane: against others there with as many finished things. In hand:");
    println!("against the same champion with as many, but not this one.");
    type Kind = fn(&Thing) -> bool;
    let kinds: [(&str, Kind); 3] = [
        ("Items", |thing| matches!(thing, Thing::Item(_))),
        ("Champions", |thing| matches!(thing, Thing::Champion(_))),
        ("Classes", |thing| matches!(thing, Thing::Class(_))),
    ];
    for (name, is) in kinds {
        let some: Vec<&Place> = all.iter().filter(|one| is(&one.thing)).collect();
        println!("\n{name}\n| | fights | real | simulated | off | in lane | in hand |");
        println!("|---|---|---|---|---|---|---|");
        if some.len() <= 2 * SHOWN {
            rows(&some, names);
        } else {
            rows(&some[..SHOWN], names);
            println!("| … | | | | | | |");
            rows(&some[some.len() - SHOWN..], names);
        }
    }
}
