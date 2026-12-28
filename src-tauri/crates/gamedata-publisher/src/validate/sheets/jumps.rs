//! The champions whose sheet says much more or much less than the published one did, in what a
//! plain fight adds up or in all the damage written. A jump holds the database, unless the game's
//! data for that champion is as it was and only our code moved: what we changed on purpose has
//! passed our tests, so it goes out and is told.

use std::collections::{BTreeMap, BTreeSet};

use gamedata::cdn::codes;
use serde_json::Value;

use super::measure::{self, Measure};
use super::written::{written, Written};
use super::{kit, Database, Reasons};
use crate::limits::MAX_SHEET_RATIO;

// From nothing there is no ratio: an ability that gains numbers was read better than before.
fn far(was: f64, is: f64) -> bool {
    was > 0.0 && (is > was * MAX_SHEET_RATIO || is < was / MAX_SHEET_RATIO)
}

fn apart(was: Measure, is: Measure) -> bool {
    far(was.hits, is.hits) || far(was.damage, is.damage)
}

// Only the order of a sum moves it this little.
fn close(was: f64, is: f64) -> bool {
    (was - is).abs() <= was.abs() * 1e-9
}

fn same(was: Measure, is: Measure) -> bool {
    close(was.hits, is.hits) && close(was.damage, is.damage)
}

// Each as (without, with) what only lands with the stacks full. The second is what the ability does;
// the first still counts when it does not add up to the same, so that a large piece hides no change
// of a hit. What only moved from one to the other is no jump.
fn jumped(was: (Measure, Measure), is: (Measure, Measure)) -> bool {
    apart(was.1, is.1) || (!same(was.1, is.1) && apart(was.0, is.0))
}

// The proof writes in each sheet a short name of everything it was read from.
fn same_data(before: &Value, after: &Value) -> bool {
    let record = |sheet: &'_ Value| sheet.get("proof")?.get("record")?.as_str().map(str::to_string);
    record(before).is_some_and(|was| record(after) == Some(was))
}

// Read as zero, or wiped out.
fn gone(was: f64, is: f64) -> bool {
    was > 0.0 && is == 0.0
}

// All of an ability's damage far apart, or what it deals again; or what its hits, or its mechanics,
// wrote of it gone and at least half of that nowhere in the other: a zero that the other half would
// hide. Where most of it shows there, it only moved.
fn written_jumped(was: Written, is: Written) -> bool {
    let fell = was.all() - is.all();
    let lost = |was: f64, is: f64| gone(was, is) && fell >= was / 2.0;
    far(was.all(), is.all()) || far(was.again, is.again) || lost(was.own, is.own) || lost(was.mechanics, is.mechanics)
}

fn entry<T: Copy + Default>(all: &BTreeMap<String, T>, ability: &str) -> T {
    all.get(ability).copied().unwrap_or_default()
}

struct Jump {
    ability: String,
    said: String,
    silenced: bool,
}

struct Sheet {
    hit: BTreeMap<String, Measure>,
    full: BTreeMap<String, Measure>,
    written: BTreeMap<String, Written>,
}

impl Sheet {
    fn of(kit: &Value) -> Self {
        let (hit, full) = (measure::abilities(kit), measure::with_full_stacks(kit));
        Self { hit, full, written: written(kit) }
    }

    fn damage(&self) -> f64 {
        self.written.values().map(|ability| ability.all()).sum()
    }

    fn again(&self) -> f64 {
        self.written.values().map(|ability| ability.again).sum()
    }
}

// `kept`: the champion writes as much damage as before, so what left one ability only moved.
fn jump(was: &Sheet, is: &Sheet, ability: &str, kept: bool) -> Option<Jump> {
    let plain = |sheet: &Sheet| (entry(&sheet.hit, ability), entry(&sheet.full, ability));
    let (before, after) = (plain(was), plain(is));
    let (all_before, all_after) = (entry(&was.written, ability), entry(&is.written, ability));
    let metered = jumped(before, after);
    let written = !kept && written_jumped(all_before, all_after);
    if !metered && !written {
        return None;
    }
    let said = if metered {
        format!("{} -> {}", before.1, after.1)
    } else if !close(all_before.again, all_after.again) {
        format!("{} of other damage dealt again -> {}", all_before.again, all_after.again)
    } else {
        format!("{:.0} damage written -> {:.0}", all_before.all(), all_after.all())
    };
    // Zero or not: what is added here needs no common unit.
    let nothing = gone(all_before.all() + all_before.again, all_after.all() + all_after.again);
    let silenced = gone(before.1.damage, after.1.damage) || (written && nothing);
    Some(Jump { ability: ability.to_string(), said, silenced })
}

/// Holds the champions that jumped; what jumped by our own code alone comes back, to be told.
/// `same_reading`: the code that read the published sheets read these.
pub(super) fn check(published: &Database, db: &Database, same_reading: bool, reasons: &mut Reasons) -> Vec<String> {
    let mut ours = Vec::new();
    for champion in &db.champions {
        let id = &champion.id;
        // A champion without a sheet is for `missing`: here both have one, and they are told apart.
        let (Some(before), Some(after)) = (kit(published, id), kit(db, id)) else { continue };
        let code_alone = !same_reading && same_data(before, after);
        let (was, is) = (Sheet::of(before), Sheet::of(after));
        if gone(was.damage(), is.damage()) {
            let case = format!("{id} dealt damage and now deals none");
            reasons.add(codes::DAMAGE_LOST, format!("champion {id}"), case);
            continue;
        }
        // Damage that only changed place, in an ability or a piece, is still in the sheet.
        let kept = close(was.damage(), is.damage()) && close(was.again(), is.again());
        let names: BTreeSet<&String> = was.full.keys().chain(was.written.keys()).collect();
        for Jump { ability, said, silenced } in names.into_iter().filter_map(|name| jump(&was, &is, name, kept)) {
            let case = format!("{id} {ability}: {said}");
            // A mistake of ours may just as well silence an ability: that still holds.
            if code_alone && (kept || !silenced) {
                ours.push(case);
            } else {
                reasons.add(codes::SHEET_JUMP, format!("champion {id} {ability}"), case);
            }
        }
    }
    ours
}
