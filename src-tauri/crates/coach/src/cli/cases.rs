//! Runs a list of situations and prints them side by side, as a Markdown table.

use std::time::Instant;

use coach::{advise_with, Effort};

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;
use super::show::boots;

/// Words of a line, with quotes around those that have spaces inside.
fn words(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for letter in line.chars() {
        match letter {
            '"' => quoted = !quoted,
            ' ' if !quoted => out.push(String::new()),
            other => out
                .iter_mut()
                .last()
                .into_iter()
                .for_each(|w| w.push(other)),
        }
    }
    out.retain(|word| !word.is_empty());
    out
}

pub fn run(file: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let table = typical(&data)?;
    println!("| case | order | boots | now | second | behind | gain | ms | calls |");
    println!("|---|---|---|---|---|---|---|---|---|");
    let lines = text.lines().map(str::trim);
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let (name, what) = line
            .split_once('|')
            .ok_or(format!("{line}: no name before a |"))?;
        let asked = parse(&data.sheets, &names, &words(what))?;
        let effort = Effort {
            steady: asked.steady,
            ..Effort::default()
        };
        let begun = Instant::now();
        let answer = advise_with(&data.sheets, &table, &asked.known, &effort)
            .ok_or(format!("{name}: no sheet"))?;
        let took = begun.elapsed().as_secs_f64() * 1000.0;
        let (second, behind) = match &answer.runner_up {
            Some((order, behind)) => (names.list(order), format!("{behind:.2}")),
            None => ("-".to_string(), "-".to_string()),
        };
        let refused = match answer.refused {
            0 => String::new(),
            count => format!(" ({count} fights refused)"),
        };
        println!(
            "| {}{refused} | {} | {} | {} | {second} | {behind} | {:.2} | {took:.0} | {} |",
            name.trim(),
            names.list(&answer.order),
            boots(&names, &answer),
            names.list(&answer.buy_now.buy),
            answer.gain,
            answer.calls
        );
    }
    Ok(())
}
