//! "From X to Y based on your missing Health".

use gamedata::kit::{Formula, Scope, Stat};

use crate::calc::{add, clamp, constant};
use crate::make::{Read, Reader};

const LAST_LEVEL: u8 = 18;

/// What comes on top of `low` as the owner's health goes, up to `high`. It is kept apart from the
/// low end because a bound holds for a whole amount. The record says between which shares of health
/// it moves, where the game does not use all of them.
pub fn with_missing_health(r: &Reader, low: &Formula, high: &Formula) -> Read<Formula> {
    let gap = |level: u8| high.value(1, level, &|_| 0.0) - low.value(1, level, &|_| 0.0);
    let most = gap(1);
    if (2..=LAST_LEVEL).any(|level| (gap(level) - most).abs() > 1e-4) {
        return Err("the two ends of a range move apart with the level".to_string());
    }
    let starts = 1.0 - r.opt("HighCurrentHealthThreshold").unwrap_or(1.0);
    let ends = 1.0 - r.opt("LowCurrentHealthThreshold").unwrap_or(0.0);
    if ends <= starts {
        return Err(format!("a range of missing health from {starts} to {ends}"));
    }
    let slope = most / (ends - starts);
    let mut rest = r.of(Stat::MissingHealthFraction, Scope::Total, slope);
    if starts > 0.0 {
        rest = add(rest, constant(-starts * slope));
    }
    Ok(clamp(rest, Some(0.0), Some(most)))
}
