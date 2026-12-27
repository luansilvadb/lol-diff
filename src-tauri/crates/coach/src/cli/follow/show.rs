//! The tables of `coach follow`.

use coach::follow::{Account, Excess, Figure, Kind, OfLane, Report, Side, BEFORE};

use crate::cli::names::Names;

/// Rows of the longest lists.
const CHAMPIONS: usize = 15;
const EXCESSES: usize = 25;
const UNHEARD: usize = 30;

fn figure(one: &Figure) -> String {
    match one.known {
        true => format!("{:+.2} ±{:.2}", one.mean, one.margin),
        false => "-".to_string(),
    }
}

fn head(cells: &str) {
    println!("| {cells} |");
    println!("|{}", "---|".repeat(cells.split('|').count()));
}

fn account(name: &str, one: &Account) {
    if one.wins.matches == 0 {
        return;
    }
    let odds = if one.at_odds() { "yes" } else { "" };
    let [wins, gold, score] = [&one.wins, &one.gold, &one.score].map(figure);
    println!(
        "| {name} | {} | {wins} | {gold} | {score} | {odds} |",
        one.wins.matches
    );
}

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

fn side(title: &str, one: &Side, name: &dyn Fn(u32) -> String) {
    println!(
        "\n# {title}: {} looked at; the engine and most people part in {}, where {} did as the engine says and {} as most people do",
        one.asked, one.parted, one.with_engine, one.with_most
    );
    head("with the engine over with most people | matches | won more in 100 | gold | kills and assists less deaths | at odds");
    account("all", &one.all);
    let [open, hidden] = &one.halves;
    account("half to look at", open);
    account("hidden half", hidden);
    one.classes
        .iter()
        .for_each(|(name, one)| account(name, one));
    one.lanes.iter().for_each(|(name, one)| account(name, one));
    let steps = one.steps.iter().filter(|(step, _)| **step != BEFORE);
    steps.for_each(|(step, one)| account(&format!("item {step}"), one));
    for loss in &one.loss {
        let with = if loss.common { "with" } else { "without" };
        println!(
            "every decision, {with} how common it is held equal: {} matches in 100 for each s a minute left behind, {} for each tenth of the best",
            figure(&loss.second), figure(&loss.tenth)
        );
    }
    let all = &one.excess;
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
    println!(
        "\nWhat the engine goes for was made by fewer than 30 people in {} of {}",
        one.untried, one.asked
    );
    head("champion | item | what | times told | times made");
    for one in one.unheard.iter().take(UNHEARD) {
        println!(
            "| {} | {} | {} | {} | {} |",
            one.champion,
            one.step,
            name(one.id),
            one.told,
            one.made
        );
    }
}

fn champions(report: &Report) {
    let all = report.champions.iter();
    let mut all: Vec<(&str, &str, &OfLane)> = all
        .flat_map(|(champion, lanes)| {
            lanes
                .iter()
                .map(move |(lane, one)| (champion.as_str(), *lane, one))
        })
        .filter(|(.., one)| one.items.wins.known)
        .collect();
    all.sort_by(|a, b| b.2.said.wins.total_cmp(&a.2.said.wins));
    let list = |title: &str, some: &[(&str, &str, &OfLane)]| {
        println!("\n{title}");
        head("champion | lane | matches | won more in 100 | runes | verdict | untried");
        for (champion, lane, one) in some {
            let untried = if one.untried { "yes" } else { "" };
            println!(
                "| {champion} | {lane} | {} | {} | {} | {} | {untried} |",
                one.said.matches,
                figure(&one.items.wins),
                figure(&one.runes.wins),
                one.verdict.name()
            );
        }
    };
    println!(
        "\n{} champions in a lane have enough to tell anything",
        all.len()
    );
    let (best, worst) = all.split_at(all.len().div_ceil(2));
    list("The best", &best[..best.len().min(CHAMPIONS)]);
    list("The worst", &worst[worst.len().saturating_sub(CHAMPIONS)..]);
}

pub fn report(report: &Report, names: &Names) {
    side("Purchases", &report.items, &|id| names.item(id));
    let pair = |id: u32| format!("{} + {}", names.spell(id / 100), names.spell(id % 100));
    let page = |id: u32| format!("{} + {}", names.rune(id / 10_000), names.rune(id % 10_000));
    for (title, one) in &report.runes {
        if one.asked == 0 {
            continue;
        }
        match *title {
            "spells" => side(title, one, &pair),
            "pages" => side(title, one, &page),
            _ => side(title, one, &|id| names.rune(id)),
        }
    }
    champions(report);
    println!(
        "\nmatches: {}; champions by verdict: {:?}",
        report.matches, report.verdicts
    );
    let total = &report.total;
    println!(
        "total {:+.2} ±{:.2} matches in 100",
        total.wins, total.margin
    );
}
