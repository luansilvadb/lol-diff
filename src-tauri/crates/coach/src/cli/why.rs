use std::time::Instant;

use coach::{advise_with, why_all, Why};

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;

fn show(names: &Names, why: &Why) {
    let list = |all: &[(String, f64)]| -> String {
        let told: Vec<String> = all
            .iter()
            .map(|(name, s)| format!("{name} {s:.3}"))
            .collect();
        told.join(", ")
    };
    let [lane, meet, team] = why.scenes;
    println!(
        "{} at minute {:.0}{}: {:.3} s a minute (lane {lane:.3}, encounters {meet:.3}, teams {team:.3}, walking {:.3})",
        names.list(&[why.item]),
        why.minute,
        if why.long { " (long match)" } else { "" },
        why.gain,
        why.walking
    );
    println!("  against  {}", list(&why.enemies));
    println!(
        "  numbers  {:.3}; effects: {}",
        why.stats,
        list(&why.effects)
    );
    if let Some((other, behind)) = why.second {
        println!("  second   {}, {behind:.3} s behind", names.list(&[other]));
    }
}

pub fn run(args: &[String]) -> Result<(), String> {
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let asked = parse(&data.sheets, &names, args)?;
    let table = typical(&data)?;
    let (sheets, known, effort) = (&data.sheets, &asked.known, &asked.effort);
    let answer =
        advise_with(sheets, &table, known, effort).ok_or("no sheet describes this champion")?;
    let begun = Instant::now();
    let order = &answer.order;
    let all = why_all(sheets, &table, known, order, order, effort).map_err(|e| e.to_string())?;
    let took = begun.elapsed().as_secs_f64() * 1000.0;
    all.iter().for_each(|why| show(&names, why));
    let late = order
        .iter()
        .filter(|&&id| all.iter().all(|why| why.item != id));
    for &item in late {
        println!("{}: nothing to tell", names.list(&[item]));
    }
    let calls: usize = all.iter().map(|why| why.calls).sum();
    println!("{calls} fights, {took:.0} ms");
    Ok(())
}
