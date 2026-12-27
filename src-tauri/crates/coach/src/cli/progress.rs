//! `coach progress`: one more reading of how far the engine has come, from what `coach follow` found.

use std::path::Path;

use coach::progress::{add, stored, summed};
use gamedata::{ProgressFile, ProgressReading, Verdict};
use serde_json::{json, Map, Value};

use super::load::{read, write};

fn expand_history(value: &mut Value) -> Result<(), String> {
    let readings = value.get_mut("readings").and_then(Value::as_array_mut)
        .ok_or_else(|| "progress file has no readings".to_string())?;
    for reading in readings.iter_mut().filter(|one| one.get("patch").is_none()) {
        let champions = reading.get_mut("champions").and_then(Value::as_object_mut)
            .ok_or_else(|| "summary has no champions".to_string())?;
        for lanes in champions.values_mut() {
            let lanes = lanes.as_object_mut().ok_or_else(|| "summary lanes are not an object".to_string())?;
            for lane in lanes.values_mut() {
                let figures = lane.as_array().ok_or_else(|| "summary lane is not an array".to_string())?;
                if figures.len() != 5 { return Err("summary lane has the wrong number of figures".to_string()); }
                let mut fields = Map::new();
                fields.insert("verdict".to_string(), figures[0].clone());
                for (key, index) in [("wins", 1), ("margin", 2), ("runes_wins", 3), ("runes_margin", 4)] {
                    if !figures[index].is_null() { fields.insert(key.to_string(), figures[index].clone()); }
                }
                fields.insert("matches".to_string(), Value::from(0));
                *lane = Value::Object(fields);
            }
        }
        let fields = reading.as_object_mut().ok_or_else(|| "summary is not an object".to_string())?;
        fields.insert("patch".to_string(), Value::String(String::new()));
        fields.insert("matches".to_string(), Value::from(0));
        fields.insert("total".to_string(), json!({ "wins": 0, "margin": 0 }));
        fields.insert("tiers".to_string(), json!({}));
    }
    Ok(())
}

fn read_kept(path: &Path) -> Result<ProgressFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut value: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    expand_history(&mut value)?;
    serde_json::from_value(value).map_err(|e| format!("{}: {e}", path.display()))
}

fn show(reading: &ProgressReading) {
    let lanes = || reading.champions.values().flat_map(|lanes| lanes.values());
    let of = |verdict: Verdict| lanes().filter(|one| one.verdict == verdict).count();
    println!(
        "{} (patch {}): {} champions in {} lanes, of {} matches",
        reading.at,
        reading.patch,
        reading.champions.len(),
        lanes().count(),
        reading.matches
    );
    println!(
        "{} pass, {} tie, {} lose, {} are being measured, {} of them for want of anyone who tried",
        of(Verdict::Passes),
        of(Verdict::Ties),
        of(Verdict::Loses),
        of(Verdict::Measuring),
        lanes().filter(|one| one.untried).count()
    );
}

pub fn run(found: &str, output: &str) -> Result<(), String> {
    let output = Path::new(output);
    // One that is there and does not read stops here: it holds every reading made so far.
    let mut kept = match output.exists() {
        true => read_kept(output)?,
        false => ProgressFile::default(),
    };
    let reading = summed(read(Path::new(found))?)?;
    if kept.readings.contains(&reading) {
        eprintln!("the same measurement is already there: this adds it once more");
    }
    show(&reading);
    add(&mut kept, reading);
    let packed = stored(&kept).map_err(|e| e.to_string())?;
    write(output, &packed)?;
    let size = std::fs::metadata(output).map_err(|e| e.to_string())?.len();
    println!("{} readings, {size} bytes", kept.readings.len());
    Ok(())
}
