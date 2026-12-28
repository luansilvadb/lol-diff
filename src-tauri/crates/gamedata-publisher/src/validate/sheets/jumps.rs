//! The champions whose sheet says much more or much less than the published one did. A jump holds
//! the database, unless the game's data for that champion is as it was and only our code moved: what
//! we changed on purpose has passed our tests, so it goes out and is told.

use std::collections::BTreeMap;

use gamedata::cdn::codes;
use serde_json::Value;

use super::measure::{self, Measure};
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

type Read = (Measure, Measure);

fn read(all: &(BTreeMap<String, Measure>, BTreeMap<String, Measure>), ability: &str) -> Read {
    let of = |map: &BTreeMap<String, Measure>| map.get(ability).copied().unwrap_or_default();
    (of(&all.0), of(&all.1))
}

// The abilities of a champion that jumped from one sheet to the other.
fn moved(before: &Value, after: &Value) -> Vec<(String, Read, Read)> {
    let both = |sheet| (measure::abilities(sheet), measure::with_full_stacks(sheet));
    let (was, is) = (both(before), both(after));
    let all = was.1.keys().map(|ability| (ability.clone(), read(&was, ability), read(&is, ability)));
    all.filter(|(_, was, is)| jumped(*was, *is)).collect()
}

/// Holds the champions that jumped; what jumped by our own code alone comes back, to be told.
/// `same_reading`: the code that read the published sheets read these.
pub(super) fn check(published: &Database, db: &Database, same_reading: bool, reasons: &mut Reasons) -> Vec<String> {
    let mut ours = Vec::new();
    for champion in &db.champions {
        let id = &champion.id;
        // A champion without a sheet is for `missing`: here both have one, and they are told apart.
        let (Some(before), Some(after)) = (kit(published, id), kit(db, id)) else { continue };
        if measure::deals_damage(before) && !measure::deals_damage(after) {
            let case = format!("{id} dealt damage and now deals none");
            reasons.add(codes::DAMAGE_LOST, format!("champion {id}"), case);
            continue;
        }
        let code_alone = !same_reading && same_data(before, after);
        // Damage the meter does not count by its key, such as a piece's, is still in the sheet.
        let kept = close(measure::everywhere(before), measure::everywhere(after));
        for (ability, was, is) in moved(before, after) {
            let case = format!("{id} {ability}: {} -> {}", was.1, is.1);
            // A mistake of ours may just as well silence an ability: that still holds.
            if code_alone && (kept || !(was.1.damage > 0.0 && is.1.damage == 0.0)) {
                ours.push(case);
            } else {
                reasons.add(codes::SHEET_JUMP, format!("champion {id} {ability}"), case);
            }
        }
    }
    ours
}
