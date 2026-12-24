//! A pick made before the enemy laner is known.

use gamedata::Champion;

use super::counter_list::counter_list;
use super::matchup::{sum_deltas, Verdict};
use crate::attributes::ChampionNumbers;
use crate::{EngineError, Overrides, Reason};

/// Blind pick safety when the enemy laner is unknown: fewer known counters = safer.
pub fn blind_score(me: &Champion, overrides: Option<&Overrides>) -> Result<Verdict, EngineError> {
    let mut reasons = Vec::new();
    let countered = counter_list(&me.id, overrides)?.len();
    if countered == 0 {
        reasons.push(Reason::new(4.0, "reason.noHardCounters"));
    } else if countered >= 6 {
        reasons.push(Reason::new(-4.0, "reason.riskyBlind"));
    }
    if me.rating("toughness") >= 2.0 && me.rating("mobility") >= 2.0 {
        reasons.push(Reason::new(3.0, "reason.safeBlind"));
    }
    if me.rating("difficulty") >= 3.0 {
        reasons.push(Reason::new(-2.0, "reason.hardMechanics"));
    }
    Ok(Verdict { score: 60.0 + sum_deltas(&reasons), reasons })
}
