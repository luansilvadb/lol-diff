//! The tables of `coach follow`.

use coach::follow::{Account, Figure, OfLane, Report, Side, BEFORE};

use super::exaggerated::excesses;
use crate::cli::names::Names;

/// Rows of the longest lists.
const CHAMPIONS: usize = 15;
const UNHEARD: usize = 30;

pub fn figure(one: &Figure) -> String {
    match one.known {
        true => format!("{:+.2} ±{:.2}", one.mean, one.margin),
        false => "not measured".to_string(),
    }
}

pub fn head(cells: &str) {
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
    excesses(&one.excess, name);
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
    all.sort_by(|a, b| b.2.items.wins.mean.total_cmp(&a.2.items.wins.mean));
    let list = |title: &str, some: &[(&str, &str, &OfLane)]| {
        println!("\n{title}");
        head("champion | lane | matches | won more in 100 | items | runes | both | untried");
        for (champion, lane, one) in some {
            let untried = if one.untried { "yes" } else { "" };
            println!(
                "| {champion} | {lane} | {} | {} | {} | {} | {} | {untried} |",
                one.matches,
                figure(&one.items.wins),
                one.items_verdict.name(),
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

/// How often the short account asked above goes for what the app would, in the last `--whole`.
fn agreement(report: &Report) {
    let Some(one) = report.agreement else {
        println!("\nhow far the short account agrees with the app was not measured (--whole)");
        return;
    };
    println!(
        "\nthe short account and the app agree on the item in {} of {}; on the keystone in {}, the page in {} and the spells in {} of {} matches",
        one.items, one.decisions, one.keystones, one.pages, one.spells, one.matches
    );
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
    if !report.lesser.things.is_empty() {
        println!("\n# Lesser runes, each against the others of its row");
        excesses(&report.lesser, &|id| names.rune(id));
    }
    champions(report);
    agreement(report);
    println!(
        "\nmatches: {}; champions by verdict: {:?}",
        report.matches, report.verdicts
    );
    match &report.total {
        Some(total) => println!(
            "total {:+.2} ±{:.2} matches in 100",
            total.wins, total.margin
        ),
        None => println!("total not measured"),
    }
}
