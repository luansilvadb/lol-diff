use std::time::Instant;

use coach::{advise_with, explain_match, Effort};

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;
use super::show::{show, show_reasons};

pub fn run(args: &[String]) -> Result<(), String> {
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let asked = parse(&data.sheets, &names, args)?;
    let table = typical(&data)?;
    let effort = Effort {
        steady: asked.steady,
        ..Effort::default()
    };
    let begun = Instant::now();
    let answer = advise_with(&data.sheets, &table, &asked.known, &effort)
        .ok_or("no sheet describes this champion")?;
    let took = begun.elapsed();
    show(&names, &answer);
    println!(
        "{} judge calls in {:.0} ms",
        answer.calls,
        took.as_secs_f64() * 1000.0
    );
    if asked.explain {
        let why = explain_match(&data.sheets, &table, &asked.known, &effort);
        if let Some((_, reasons)) = why {
            show_reasons(&names, &reasons);
        }
    }
    Ok(())
}
