//! The basic attack, from the character record.

use gamedata::kit::Attack;
use serde_json::Value as Json;

use crate::formula::algebra::round;
use crate::game::Records;

/// Reach up to this is a melee champion's.
pub const MELEE_REACH: f64 = 325.0;
/// The windup the game assumes when a record gives no offset.
const BASE_WINDUP: f64 = 0.3;

fn value(node: &Json, key: &str) -> Option<f64> {
    let field = node.get(key)?;
    field.as_f64().or_else(|| field.get("baseValue")?.as_f64())
}

// Either the two times of the swing, or an offset from the usual fraction.
fn windup(records: &Records) -> f64 {
    let Some(basic) = records.root.get("basicAttack") else {
        return BASE_WINDUP;
    };
    match (value(basic, "mAttackCastTime"), value(basic, "mAttackTotalTime")) {
        (Some(cast), Some(total)) if total > 0.0 => cast / total,
        _ => BASE_WINDUP + value(basic, "mAttackDelayCastOffsetPercent").unwrap_or(0.0),
    }
}

// The flight of the first of the champion's attack records that has one.
fn missile(records: &Records, reach: f64) -> Option<f64> {
    let name = format!("{}BasicAttack", records.alias);
    let spell = records.named(&name)?;
    super::flight::missile_speed(&[spell], Some(reach))
}

pub fn attack(records: &Records) -> Attack {
    let read = |key: &str| value(records.root, key).unwrap_or(0.0);
    let range = read("attackRangeModifiable");
    let ranged = range > MELEE_REACH;
    Attack {
        range: round(range),
        ranged,
        windup: round(windup(records)),
        base_attack_speed: round(read("attackSpeedModifiable")),
        attack_speed_ratio: round(read("attackSpeedRatioModifiable")),
        attack_speed_per_level: round(read("attackSpeedPerLevelModifiable") / 100.0),
        base_growth_per_level: None,
        ranged_from_level: None,
        missile_speed: ranged.then(|| missile(records, range)).flatten(),
    }
}
