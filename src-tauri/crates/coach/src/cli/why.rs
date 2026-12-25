use std::time::Instant;

use coach::{advise_with, why};

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;

pub fn run(args: &[String]) -> Result<(), String> {
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let asked = parse(&data.sheets, &names, args)?;
    let table = typical(&data)?;
    let (sheets, known, effort) = (&data.sheets, &asked.known, &asked.effort);
    let answer =
        advise_with(sheets, &table, known, effort).ok_or("no sheet describes this champion")?;
    let list = |all: &[(String, f64)]| -> String {
        let told: Vec<String> = all
            .iter()
            .map(|(name, s)| format!("{name} {s:.3}"))
            .collect();
        told.join(", ")
    };
    for &item in &answer.order {
        let begun = Instant::now();
        let Some(why) = why(sheets, &table, known, &answer.order, item, effort) else {
            println!("{}: the match is over by then", names.list(&[item]));
            continue;
        };
        let took = begun.elapsed().as_secs_f64() * 1000.0;
        let [lane, meet, team] = why.scenes;
        println!(
            "{} at minute {:.0}: {:.3} s a minute (lane {lane:.3}, encounters {meet:.3}, teams {team:.3}, walking {:.3})",
            names.list(&[item]),
            why.minute,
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
        println!("  {} fights, {took:.0} ms", why.calls);
    }
    Ok(())
}
