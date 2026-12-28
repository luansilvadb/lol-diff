//! `coach follow`: did whoever bought what the engine tells win more?

mod asked;
mod asking;
mod bringing;
mod day;
mod exaggerated;
mod kept;
mod looked;
mod show;
mod telling;
mod whole;
mod whole_runes;

use std::path::Path;

use coach::follow::{merged, of_item, of_rune, Agreement, Kind, Report, Teller};
use serde_json::Value;

use super::load::{data, read, root, strength, typical, write, Data};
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

/// Writes the report. One champion measured by itself takes its place in what is there.
fn keep(report: &Report, champion: Option<&str>) -> Result<(), String> {
    let path = root().join("target/auditoria/conselho.json");
    if champion.is_none() || !path.exists() {
        return write(&path, report);
    }
    let after = serde_json::to_value(report).map_err(|e| e.to_string())?;
    let all = merged(read::<Value>(&path)?, after)?;
    println!(
        "{}: only the champions measured now were replaced; the figures of everybody are still those of before",
        path.display()
    );
    write(&path, &all)
}

/// Of `--whole`.
fn agreement() -> std::path::PathBuf {
    kept::folder().join("acordo.json")
}

pub fn run(folder: &str, args: &[String]) -> Result<(), String> {
    let asked = asked::read(args)?;
    let folder = Path::new(folder);
    let data = data()?;
    let typical = typical(&data)?;
    let known = (&data, &typical);
    if let Some(count) = asked.whole {
        let [decisions, items] = whole::run(folder, &asked, count, known)?;
        let count = count.div_ceil(FEWER);
        let [matches, keystones, pages, spells] = whole_runes::run(folder, &asked, count, known)?;
        let found = Agreement {
            decisions,
            items,
            matches,
            keystones,
            pages,
            spells,
        };
        return write(&agreement(), &found);
    }
    let strength = strength()?;
    let mut teller = Teller::new(&strength, asked.seed);
    let items = asking::purchases(folder, &asked, known, &mut teller)?;
    let brought = bringing::brought(folder, &asked, known, &mut teller)?;
    let [of_item, of_rune] = kinds(&data);
    let when = (day::today(), data.gear.patch.clone());
    let mut report = Report::new(when, &items, &brought, (&of_item, &of_rune));
    report.agreement = read(&agreement()).ok();
    show::report(&report, &Names::new(&data.sheets)?);
    keep(&report, asked.champion.as_deref())
}
