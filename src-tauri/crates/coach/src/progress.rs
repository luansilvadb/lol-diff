//! Sums up a measurement of the advice (`coach follow`) as one more reading of `progress.json`,
//! which goes into the database and is what the app shows of how far the engine has come.

use std::collections::BTreeMap;

use gamedata::{ProgressFile, ProgressLane, ProgressReading, Verdict, ROLES};
use serde_json::{json, Value};

/// Where a champion is met in fewer than 1 in so many of its matches, a lane without an answer is
/// left out: hundreds of them would say nothing, in a file every player downloads.
const SELDOM: u32 = 10;

/// A rank measured in fewer matches than this is left out: with so few, the figure can come out past
/// anything a difference of wins can be, and the app would say that the engine loses there.
const FEWEST_OF_A_RANK: u32 = 200;

type Lanes = BTreeMap<String, ProgressLane>;

/// Two decimals, and never a zero with a sign.
fn rounded(value: f64) -> f64 {
    (value * 100.0).round() / 100.0 + 0.0
}

fn checked_day(day: &str) -> Result<(), String> {
    let is_day = day.len() == 10
        && day.bytes().enumerate().all(|(place, byte)| match place {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    // The readings are put in order by it.
    let wrong = || format!("the day of the measurement is not like 2026-12-31: {day}");
    is_day.then_some(()).ok_or_else(wrong)
}

fn checked_lane(champion: &str, lane: &str, found: &ProgressLane) -> Result<(), String> {
    if !ROLES.iter().any(|role| role.to_ascii_lowercase() == lane) {
        return Err(format!("{champion}: no lane is called {lane}"));
    }
    let items = found.wins.is_some() && found.margin.is_some();
    // Either of the two may carry the answer: the other has no figure where it has nothing to compare.
    let runes = found.runes_wins.is_some() && found.runes_margin.is_some();
    if found.verdict != Verdict::Measuring && !items && !runes {
        return Err(format!("{champion} {lane}: a verdict without its number"));
    }
    Ok(())
}

fn worth_telling(lanes: Lanes) -> Lanes {
    let all: u32 = lanes.values().map(|found| found.matches).sum();
    let told = |found: &ProgressLane| {
        found.verdict != Verdict::Measuring || found.matches.saturating_mul(SELDOM) >= all
    };
    let kept = lanes.into_iter().filter(|(_, found)| told(found));
    let round = |found: ProgressLane| ProgressLane {
        wins: found.wins.map(rounded),
        margin: found.margin.map(rounded),
        runes_wins: found.runes_wins.map(rounded),
        runes_margin: found.runes_margin.map(rounded),
        ..found
    };
    kept.map(|(lane, found)| (lane, round(found))).collect()
}

/// The measurement with only what the app shows, or what is wrong with it.
pub fn summed(mut reading: ProgressReading) -> Result<ProgressReading, String> {
    checked_day(&reading.at)?;
    for (champion, lanes) in &reading.champions {
        for (lane, found) in lanes {
            checked_lane(champion, lane, found)?;
        }
    }
    let champions = std::mem::take(&mut reading.champions).into_iter();
    reading.champions = champions
        .map(|(id, lanes)| (id, worth_telling(lanes)))
        .collect();
    reading.tiers.retain(|_, tier| tier.matches >= FEWEST_OF_A_RANK);
    let tiers = reading.tiers.values_mut();
    let numbers = tiers.flat_map(|tier| [&mut tier.wins, &mut tier.margin]);
    let total = reading.total.iter_mut();
    let total = total.flat_map(|total| [&mut total.wins, &mut total.margin]);
    for number in numbers.chain(total) {
        *number = rounded(*number);
    }
    Ok(reading)
}

/// Puts the reading in its place by date, after those of the same day. None is ever taken out.
pub fn add(kept: &mut ProgressFile, reading: ProgressReading) {
    let place = kept.readings.partition_point(|one| one.at <= reading.at);
    kept.readings.insert(place, reading);
}

/// Keeps full detail only for the newest reading; the screen needs four lane figures from history.
pub fn stored(kept: &ProgressFile) -> Result<Value, serde_json::Error> {
    let newest = kept.readings.len().saturating_sub(1);
    let readings = kept.readings.iter().enumerate().map(|(index, reading)| {
        if index == newest {
            return serde_json::to_value(reading);
        }
        let champions = reading.champions.iter().map(|(id, lanes)| {
            let lanes = lanes.iter().map(|(role, lane)| {
                (role.clone(), json!([lane.verdict, lane.wins, lane.margin, lane.runes_wins, lane.runes_margin]))
            }).collect::<serde_json::Map<_, _>>();
            (id.clone(), Value::Object(lanes))
        }).collect::<serde_json::Map<_, _>>();
        Ok(json!({ "at": reading.at, "champions": champions }))
    }).collect::<Result<Vec<_>, _>>()?;
    Ok(json!({ "readings": readings }))
}
