use std::time::Instant;

use coach::{settle_perks, Page};

use super::args::parse;
use super::load::{data, typical};
use super::names::Names;

fn told(names: &Names, page: &Page) -> String {
    let list = |ids: &[u32], name: &dyn Fn(u32) -> String| -> String {
        let told: Vec<String> = ids.iter().map(|&id| name(id)).collect();
        told.join(", ")
    };
    format!(
        "{} | {} | {}",
        list(&page.runes, &|id| names.rune(id)),
        list(&page.shards, &|id| names.shard(id)),
        list(&page.spells, &|id| names.spell(id))
    )
}

pub fn run(args: &[String]) -> Result<(), String> {
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let asked = parse(&data.sheets, &names, args)?;
    let table = typical(&data)?;
    let passes = if asked.passes == 0 { 2 } else { asked.passes };
    let begun = Instant::now();
    let all = settle_perks(&data.sheets, &table, &asked.known, &asked.effort, passes)
        .ok_or("no sheet describes this champion")?;
    let took = begun.elapsed().as_secs_f64() * 1000.0;
    for one in &all {
        println!("path    {}", names.list(&one.order));
        println!("page    {}", told(&names, &one.page));
        let [lane, meet, team, outside] = one.parts;
        println!(
            "gain    {:.3} s a minute over no runes (lane {lane:.2}, encounters {meet:.2}, teams {team:.2}, outside {outside:.2})",
            one.gain
        );
        if let Some((page, behind)) = &one.second {
            println!("second  {} ({behind:.3} s behind)", told(&names, page));
        }
        let unseen: Vec<String> = one.unseen.iter().map(|&id| names.rune(id)).collect();
        println!(
            "unseen  {}; {} questions so far",
            unseen.join(", "),
            one.calls
        );
    }
    println!("{passes} passes in {took:.0} ms");
    Ok(())
}
