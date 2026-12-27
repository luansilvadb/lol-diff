//! `coach follow`: did whoever bought what the engine tells win more?

mod asked;
mod asking;
mod bringing;
mod day;
mod kept;
mod show;
mod whole;
mod whole_runes;

use std::path::Path;

use coach::follow::{of_item, of_rune, Kind, Report, Teller};

use super::load::{data, root, strength, typical, write, Data};
use super::names::Names;

/// Runes take longer to be asked about in full: one match for so many decisions.
const FEWER: usize = 5;

/// The kinds of effect of an item, and of a rune. Two spells and a tree have none.
fn kinds(data: &Data) -> [impl Fn(u32) -> Vec<Kind> + '_; 2] {
    [true, false].map(|items| {
        move |id: u32| {
            if items {
                let sheet = data.sheets.items().find(|sheet| sheet.id == id);
                sheet.map(of_item).unwrap_or_default()
            } else {
                let sheet = data.sheets.runes().find(|sheet| sheet.id == id);
                sheet.map(of_rune).unwrap_or_default()
            }
        }
    })
}

pub fn run(folder: &str, args: &[String]) -> Result<(), String> {
    let asked = asked::read(args)?;
    let folder = Path::new(folder);
    let data = data()?;
    let typical = typical(&data)?;
    let known = (&data, &typical);
    if let Some(count) = asked.whole {
        whole::run(folder, &asked, count, known)?;
        return whole_runes::run(folder, &asked, count.div_ceil(FEWER), known);
    }
    let strength = strength()?;
    let mut teller = Teller::new(&strength, asked.seed);
    let items = asking::purchases(folder, &asked, known, &mut teller)?;
    let brought = bringing::brought(folder, &asked, known, &mut teller)?;
    let [of_item, of_rune] = kinds(&data);
    let when = (day::today(), data.gear.patch.clone());
    let report = Report::new(when, &items, &brought, (&of_item, &of_rune));
    show::report(&report, &Names::new(&data.sheets)?);
    write(&root().join("target/auditoria/conselho.json"), &report)
}
