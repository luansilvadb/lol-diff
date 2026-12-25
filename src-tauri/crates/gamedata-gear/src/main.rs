//! `gamedata-gear <raw folder> <app data folder> <out.json> [patch]`: makes the sheets, writes
//! them and prints what was covered and what the detectors point at.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use gamedata::gear::Gear;
use gamedata_gear::{read_gear, Finding, GearError, Sources, WRITTEN_BY_HAND};

const DEFAULT_PATCH: &str = "16.24";

fn counts(gear: &Gear) -> Vec<String> {
    let mut by_category: BTreeMap<String, [usize; 4]> = BTreeMap::new();
    for item in &gear.items {
        let entry = by_category.entry(format!("{:?}", item.category)).or_default();
        entry[0] += 1;
        entry[1] += usize::from(!item.pieces.is_empty() || !item.growth.is_empty());
        entry[2] += usize::from(!item.unresolved.is_empty());
        entry[3] += usize::from(!item.review.is_empty());
    }
    let row = |(name, [all, pieces, unresolved, review]): (String, [usize; 4])| {
        format!("{name}: {all} sheets, {pieces} with pieces, {unresolved} unresolved, {review} to review")
    };
    by_category.into_iter().map(row).collect()
}

fn write(gear: &Gear, out: &PathBuf) -> Result<usize, GearError> {
    let shown = out.display().to_string();
    let bytes = serde_json::to_vec(gear).map_err(|source| GearError::Json { path: shown.clone(), source })?;
    std::fs::write(out, &bytes).map_err(|source| GearError::Read { path: shown, source })?;
    Ok(bytes.len())
}

fn report(gear: &Gear, findings: &[Finding]) {
    for line in counts(gear) {
        println!("{line}");
    }
    println!("runes: {}, shards: {}, spells: {}", gear.runes.len(), gear.shards.len(), gear.spells.len());
    println!("numbers written by hand:");
    for written in WRITTEN_BY_HAND {
        println!("  {} = {} ({})", written.effect, written.value, written.source);
    }
    println!("findings: {}", findings.len());
    for finding in findings {
        println!("  {}: {}", finding.subject, finding.what);
    }
}

fn run(raw: PathBuf, app: PathBuf, out: PathBuf, patch: &str) -> Result<(), GearError> {
    let started = Instant::now();
    let sources = Sources::load(&raw, &app)?;
    let loaded = started.elapsed();
    let (gear, findings) = read_gear(&sources, patch);
    let bytes = write(&gear, &out)?;
    report(&gear, &findings);
    println!("{bytes} bytes; loaded in {loaded:?}, done in {:?}", started.elapsed());
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(raw), Some(app), Some(out)) = (args.next(), args.next(), args.next()) else {
        eprintln!("usage: gamedata-gear <raw folder> <app data folder> <out.json> [patch]");
        return ExitCode::from(2);
    };
    let patch = args.next().unwrap_or_else(|| DEFAULT_PATCH.to_string());
    match run(raw.into(), app.into(), out.into(), &patch) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
