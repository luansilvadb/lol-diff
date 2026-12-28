//! `coach follow`: did whoever bought what the engine tells win more?

mod asked;
mod asking;
mod bringing;
mod day;
mod exaggerated;
mod kept;
mod looked;
mod mark;
mod show;
mod telling;
mod whole;
mod whole_runes;

use std::path::Path;

use coach::follow::{merged, of_item, of_rune, Agreement, Kind, Report, Teller, Whole};
use serde_json::Value;

use super::load::{data, engine_files, read, root, strength, typical, write, Data};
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

/// What the last `--whole` found, unless it was of another patch or another engine.
fn whole_of(patch: &str, engine: &str) -> Option<Agreement> {
    let path = agreement();
    if !path.exists() {
        return None;
    }
    let found = read::<Whole>(&path).ok();
    let found = found.and_then(|whole| whole.of(patch, engine));
    if found.is_none() {
        println!(
            "{}: of another patch or engine, left out; run --whole again",
            path.display()
        );
    }
    found
}

pub fn run(folder: &str, args: &[String]) -> Result<(), String> {
    let asked = asked::read(args)?;
    let folder = Path::new(folder);
    let data = data()?;
    let typical = typical(&data)?;
    let known = (&data, &typical);
    let (patch, engine) = (data.gear.patch.clone(), mark::engine(&engine_files())?);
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
        return write(
            &agreement(),
            &Whole {
                patch,
                engine,
                found,
            },
        );
    }
    let strength = strength()?;
    let mut teller = Teller::new(&strength, asked.seed);
    let [items, every] = asking::purchases(folder, &asked, known, &mut teller)?;
    let brought = bringing::brought(folder, &asked, known, &mut teller)?;
    let [of_item, of_rune] = kinds(&data);
    let when = (day::today(), patch.clone());
    let mut report = Report::new(when, (&items, &every), &brought, (&of_item, &of_rune));
    report.agreement = whole_of(&patch, &engine);
    report.engine = engine;
    show::report(&report, &Names::new(&data.sheets)?);
    keep(&report, asked.champion.as_deref())
}
