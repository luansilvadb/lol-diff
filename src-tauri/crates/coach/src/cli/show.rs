//! Answers as text.

use coach::clashes::Score;
use coach::{Answer, Matchup, Reasons};

use super::names::Names;

pub fn with_doubt(score: &Score) -> String {
    format!("{:+.2} ±{:.2}", score.mean, score.doubt)
}

pub fn boots(names: &Names, answer: &Answer) -> String {
    match answer.boots {
        Some((id, Some(at))) => format!("{} @{at:.0} min", names.item(id)),
        Some((id, None)) => format!("{} (late)", names.item(id)),
        None => "-".to_string(),
    }
}

pub fn show(names: &Names, answer: &Answer) {
    println!("order   {}", names.list(&answer.order));
    println!("boots   {}", boots(names, answer));
    let shop = &answer.buy_now;
    if shop.save {
        println!("now     save the gold ({:.0})", shop.left);
    } else {
        println!("now     {} ({:.0} left)", names.list(&shop.buy), shop.left);
    }
    if !shop.sell.is_empty() {
        println!("sell    {}", names.list(&shop.sell));
    }
    println!("gain    {:.2} s of fight over buying nothing", answer.gain);
    if let Some((order, behind)) = &answer.runner_up {
        println!("second  {} ({behind:.2} s behind)", names.list(order));
    }
    if answer.kept {
        println!("the last recommendation still stands");
    }
    if answer.refused > 0 {
        println!(
            "{} fights could not be run: a sheet is broken",
            answer.refused
        );
    }
}

fn matchups(title: &str, all: &[Matchup]) {
    println!("{title}");
    for one in all {
        let mine = if one.allies.is_empty() {
            "me".to_string()
        } else {
            format!("me, {}", one.allies.join(", "))
        };
        println!(
            "  {:3.0}%  {mine} {} {}",
            one.share * 100.0,
            if one.finds { "find" } else { "x" },
            one.enemies.join(", ")
        );
    }
}

pub fn show_reasons(names: &Names, why: &Reasons) {
    println!();
    matchups("lane against", &why.lane);
    matchups("encounter with", &why.encounter);
    matchups("team fight with", &why.team);
    println!("seconds for 1000 gold of each stat");
    for (stat, gain) in &why.stats {
        println!("  {gain:6.2}  {stat}");
    }
    println!("bought first, in ten minutes: seconds in lane, encounter and team fight");
    for (item, [lane, encounter, team]) in why.first.iter().take(12) {
        println!(
            "  {lane:6.2} {encounter:6.2} {team:6.2}  {}",
            names.item(*item)
        );
    }
    println!(
        "left out  {}",
        names.list(&why.dropped).replace(" > ", ", ")
    );
    let [lane, encounter, team] = why.cost;
    println!("a question takes {lane:.0}, {encounter:.0} and {team:.0} us");
    println!("minute weight | lane, encounter, team: share x seconds | held");
    for row in &why.path.rows {
        print!("{:6.1} {:6.3} |", row.minute, row.weight);
        for (share, margin) in row.scenes.iter().zip(row.margins) {
            print!(" {share:.2} x {margin:6.2} ");
        }
        println!("| {}", names.list(&row.held).replace(" > ", ", "));
    }
}
