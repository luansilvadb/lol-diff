//! Every champion at four levels, bare and with each finished item: what cannot be, and what
//! stands out from the rest.

mod builds;
mod cause;
mod measure;
mod run;
mod useful;

use std::collections::BTreeMap;

use fighters::Sheets;
use gamedata::gear::{Category, ItemSheet};
use serde_json::{json, Value};

use self::cause::{explain, End};
pub use self::run::person;
use self::run::{Row, LEVELS};
use super::{files, Done};

const OUT: &str = "target/auditoria/varredura.json";
/// How many of each end are listed.
const ENDS: usize = 15;

pub fn sweep() -> Done {
    let sheets = files::sheets()?;
    let (rows, wrong) = run::everyone(&sheets);
    let useful = useful::items(&sheets);
    let builds = builds::whole(&sheets);
    println!("{} fighters measured, {} impossible", rows.len(), wrong.len());
    wrong.iter().take(20).for_each(|line| println!("  {line}"));
    let mut measures = BTreeMap::new();
    for (n, name) in measure::NAMES.iter().enumerate() {
        measures.insert(
            *name,
            json!({ "champions": champions(&sheets, &rows, n), "items": with_items(&sheets, &rows, n) }),
        );
    }
    let measures = json!(measures);
    let causes = cause::count(&measures);
    println!("causes of the ends: {causes}");
    let report = json!({
        "fighters": rows.len(),
        "impossible": wrong,
        "causes": causes,
        "measures": measures,
        "items": useful,
        "whole_builds": builds,
    });
    let path = files::workspace(OUT);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(&path, serde_json::to_vec_pretty(&report)?)?;
    println!("written to {}", path.display());
    Ok(())
}

/// Items a build ends with.
pub fn finished(sheets: &Sheets) -> Vec<&ItemSheet> {
    use Category::{Boots, BootsUpgrade, Epic, Legendary, Support, Transformed};
    let kept = [Boots, BootsUpgrade, Epic, Legendary, Support, Transformed];
    let mut items: Vec<_> = sheets.items().filter(|item| kept.contains(&item.category)).collect();
    items.sort_by_key(|item| item.id);
    items
}

/// The two ends of the bare champions, for each level.
fn champions(sheets: &Sheets, rows: &[Row], measure: usize) -> Value {
    let mut out = BTreeMap::new();
    for level in LEVELS {
        let mut of_level: Vec<&Row> = rows.iter().filter(|row| row.level == level && row.item.is_none()).collect();
        of_level.sort_by(|a, b| b.of[measure].total_cmp(&a.of[measure]));
        let line = |row: &Row, end| {
            let line = json!({ "champion": row.champion, "value": round(row.of[measure]) });
            explain(sheets, row, measure, end, line)
        };
        let middle = of_level.get(of_level.len() / 2).map(|row| round(row.of[measure]));
        let largest: Vec<Value> = of_level.iter().take(ENDS).map(|row| line(row, End::Largest)).collect();
        let smallest: Vec<Value> = of_level.iter().rev().take(ENDS).map(|row| line(row, End::Smallest)).collect();
        out.insert(format!("level {level:02}"), json!({ "middle": middle, "largest": largest, "smallest": smallest }));
    }
    json!(out)
}

/// The champions an item helps the most and the least, by how much it multiplies the measure.
fn with_items(sheets: &Sheets, rows: &[Row], measure: usize) -> Value {
    let bare: BTreeMap<(&str, u8), f64> = rows
        .iter()
        .filter(|row| row.item.is_none())
        .map(|row| ((row.champion.as_str(), row.level), row.of[measure]))
        .collect();
    let mut gains: Vec<(f64, &Row, &str)> = Vec::new();
    for row in rows.iter().filter(|row| row.level == 16) {
        let (Some(item), Some(before)) = (&row.item, bare.get(&(row.champion.as_str(), row.level))) else { continue };
        gains.push((row.of[measure] / before.max(1.0), row, item));
    }
    gains.sort_by(|a, b| b.0.total_cmp(&a.0));
    let line = |(gain, row, item): &(f64, &Row, &str), end| {
        let line = json!({ "champion": row.champion, "item": item, "times": round(*gain) });
        explain(sheets, row, measure, end, line)
    };
    let largest: Vec<Value> = gains.iter().take(ENDS).map(|gain| line(gain, End::Largest)).collect();
    let smallest: Vec<Value> = gains.iter().rev().take(ENDS).map(|gain| line(gain, End::Smallest)).collect();
    json!({ "largest": largest, "smallest": smallest })
}

pub fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}
