use std::time::Instant;

use coach::advise_skills_with;

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;

pub fn run(args: &[String]) -> Result<(), String> {
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let asked = parse(&data.sheets, &names, args)?;
    let table = typical(&data)?;
    let begun = Instant::now();
    let advice = advise_skills_with(&data.sheets, &table, &asked.known, &asked.effort)
        .ok_or("no sheet describes this champion")?;
    let took = begun.elapsed().as_secs_f64() * 1000.0;
    println!("order   {} ({} now)", advice.order, advice.now);
    println!(
        "first   {}, {:.4} s a minute over the worst",
        advice.first, advice.gain
    );
    if let Some((order, behind)) = &advice.second {
        println!("second  {order} ({behind:.4} s a minute behind)");
    }
    println!("{} questions in {took:.0} ms", advice.calls);
    Ok(())
}
