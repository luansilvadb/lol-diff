//! How fast what an ability throws flies, and how far it gets where the range shown says less.

use serde_json::Value as Json;

use super::numbers::{self, GLOBAL};
use crate::formula::algebra::round;
use crate::game::Spell;

/// The game writes 20 for "no missile" and 100 on records that only time or follow something.
const NO_MISSILE: f64 = 100.0;
/// The speed the game writes where nobody chose one.
const UNSET: f64 = 347.8;
/// `mCastType` of a record that flies straight and hits whoever it meets.
const ALONG_A_LINE: u64 = 3;

fn real(speed: &f64) -> bool {
    *speed > NO_MISSILE && *speed < GLOBAL && (speed - UNSET).abs() > 0.01
}

fn movement<'a>(spell: &Spell<'a>) -> Option<&'a Json> {
    spell.field("mMissileSpec")?.get("movementComponent")
}

/// The speed that takes as long over `far` as one that starts at its own and changes on the way.
fn gathered(movement: &Json, far: f64) -> Option<f64> {
    let number = |key: &str| movement.get(key).and_then(Json::as_f64);
    let kind = movement.get("__type").and_then(Json::as_str)?;
    if !matches!(kind, "AcceleratingMovement" | "DecelToLocationMovement") {
        return None;
    }
    let (start, gain) = (number("mInitialSpeed")?, number("mAcceleration").filter(|gain| *gain != 0.0)?);
    let end = number(if gain > 0.0 { "mMaxSpeed" } else { "mMinSpeed" })?;
    let changing = ((end - start) / gain).max(0.0);
    let covered = start * changing + 0.5 * gain * changing * changing;
    let seconds = if covered >= far {
        ((start * start + 2.0 * gain * far).max(0.0).sqrt() - start) / gain
    } else {
        changing + (far - covered) / end.max(1.0)
    };
    (seconds > 0.0).then(|| far / seconds)
}

fn flight(spell: &Spell, far: Option<f64>) -> Option<f64> {
    let movement = movement(spell)?;
    let steady = || movement.get("mSpeed").or_else(|| movement.get("mInitialSpeed"))?.as_f64();
    far.and_then(|far| gathered(movement, far)).or_else(steady)
}

/// Of the first record that flies, else the speed the cast declares. `range` is how far it is thrown.
pub fn missile_speed(family: &[Spell], range: Option<f64>) -> Option<f64> {
    let far = range.map(|far| far.clamp(1.0, GLOBAL));
    let declared = || family.first()?.number("missileSpeed").filter(real);
    family.iter().find_map(|spell| flight(spell, far).filter(real)).or_else(declared).map(round)
}

/// The reach of the record itself, what the player is shown left aside.
fn cast_range(spell: &Spell) -> Option<f64> {
    let list = spell.current("castRangeValues", "castRange");
    list.get(1).or(list.first()).copied().filter(|range| *range > 1.0 && *range < GLOBAL)
}

/// The game sends it to the end of its cast range, wherever it was aimed.
fn runs_it_all(spell: &Spell) -> bool {
    let project = |movement: &Json| movement.get("mProjectTargetToCastRange").and_then(Json::as_bool);
    thrown(spell) && movement(spell).and_then(project) == Some(true)
}

fn thrown(spell: &Spell) -> bool {
    spell.field("mCastType").and_then(Json::as_u64) == Some(ALONG_A_LINE) && movement(spell).is_some()
}

/// Whether anything of the family flies straight and hits whoever it meets.
pub fn flies_straight(family: &[Spell]) -> bool {
    family.iter().any(thrown)
}

/// The range shown, unless the game's own records reach past it: a line whose record and missile
/// agree on a longer one, which the missile runs whole, or a cone that opens farther.
pub fn range(family: &[Spell]) -> Option<f64> {
    let spell = family.first()?;
    let shown = numbers::range(*spell)?;
    let longer = |reach: &f64| *reach > shown && *reach < GLOBAL;
    let agreed = || {
        let own = cast_range(spell).filter(longer)?;
        spell.number("mLineWidth").filter(|half| *half > 0.0)?;
        family.iter().skip(1).any(|other| runs_it_all(other) && cast_range(other) == Some(own)).then_some(own)
    };
    let cone = || (spell.targeting() == Some("Cone")).then(|| spell.number("castConeDistance").filter(longer)).flatten();
    agreed().or_else(cone).map(round).or(Some(shown))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn record(spell: Json) -> Json {
        json!({ "mSpell": spell })
    }

    fn flies(speed: f64) -> Json {
        record(json!({ "mMissileSpec": { "movementComponent": { "__type": "FixedSpeedMovement", "mSpeed": speed } } }))
    }

    fn speed(records: &[Json]) -> Option<f64> {
        let family: Vec<Spell> = records.iter().map(|r| Spell::new("A/B", r)).collect();
        missile_speed(&family, None)
    }

    #[test]
    fn a_record_that_only_times_something_is_no_missile() {
        let root = record(json!({ "missileSpeed": 1450.0 }));
        assert_eq!(speed(&[root, flies(100.0), flies(20.0)]), Some(1450.0));
        assert_eq!(speed(&[record(json!({ "missileSpeed": 347.79998779296875 }))]), None);
    }

    #[test]
    fn what_gathers_speed_is_timed_over_the_way() {
        let slow = record(json!({ "mMissileSpec": { "movementComponent": {
            "__type": "AcceleratingMovement", "mInitialSpeed": 100.0, "mAcceleration": 300.0, "mMaxSpeed": 750.0,
        } } }));
        let family = [Spell::new("A/B", &slow)];
        let mean = missile_speed(&family, Some(1000.0)).unwrap_or_default();
        assert!((400.0..480.0).contains(&mean), "{mean}");
    }

    #[test]
    fn a_range_only_shown_short_is_the_longer_one_the_missile_agrees_on() {
        let root = record(json!({
            "castRange": [1100.0, 1100.0], "castRangeDisplayOverride": [400.0, 400.0], "mLineWidth": 50.0,
        }));
        let missile = record(json!({
            "castRange": [1100.0, 1100.0], "mCastType": 3,
            "mMissileSpec": { "movementComponent": { "mSpeed": 2000.0, "mProjectTargetToCastRange": true } },
        }));
        let family = [Spell::new("A/Q", &root), Spell::new("A/QMissile", &missile)];
        assert_eq!(range(&family), Some(1100.0));
        // With nothing thrown that far, the record's own figure is something else.
        assert_eq!(range(&family[..1]), Some(400.0));
    }

    #[test]
    fn a_cone_that_opens_far_past_its_range_reaches_there() {
        let cone = record(json!({
            "castRange": [300.0, 300.0], "castConeDistance": 585.0,
            "mTargetingTypeData": { "__type": "Cone" },
        }));
        assert_eq!(range(&[Spell::new("A/W", &cone)]), Some(585.0));
    }
}
