//! Whether an enemy can walk out of a spell, and how wide what comes at it is.

use gamedata::kit::Target;
use serde_json::Value as Json;

use crate::formula::algebra::round;
use crate::game::Spell;

/// Pointed at a place or a direction rather than at somebody.
const POINTED: [&str; 9] = [
    "Direction",
    "DragDirection",
    "Location",
    "LocationClamped",
    "Area",
    "AreaClamped",
    "Cone",
    "TerrainLocation",
    "WallDetection",
];

/// `mCastType` of a record that flies straight and hits whoever it meets, and of one that follows
/// the unit it was sent to.
const ALONG_A_LINE: u64 = 3;
const AT_A_UNIT: u64 = 1;
/// The same of a wave that opens all around whoever casts it, wherever its record points.
const ALL_AROUND: u64 = 7;

/// The radius the game writes where nobody chose one.
const UNSET_RADII: [f64; 2] = [100.0, 210.0];
/// No area on the ground is smaller, and none that can be walked out of is larger.
const RADII: std::ops::RangeInclusive<f64> = 50.0..=1000.0;

/// Half the width of the thinnest skill shot: what is thinner only draws a trail.
const THINNEST: f64 = 25.0;
/// Past this half angle a cone is as wide as it is long, whatever the tangent says.
const WIDEST_HALF_ANGLE: f64 = 45.0;

/// Radii of something other than what hurts: what is seen, looked for, set off or picked up.
const OTHER_RADII: [&str; 19] = [
    "vision",
    "reveal",
    "search",
    "check",
    "sweetspot",
    "inner",
    "outer",
    "perstack",
    "passive",
    "trail",
    "trigger",
    "warning",
    "bubble",
    "pickup",
    "buff",
    "maximum",
    "dash",
    "replacement",
    "collision",
];
const OTHER_WIDTHS: [&str; 5] = ["tier", "tt_", "cone", "back", "empowered"];

fn cast_type(spell: &Spell) -> u64 {
    spell.field("mCastType").and_then(Json::as_u64).unwrap_or(0)
}

pub(super) fn behaves(spell: &Spell, how: &str) -> bool {
    let list = spell.field("mMissileSpec").and_then(|spec| spec.get("behaviors")).and_then(Json::as_array);
    list.into_iter().flatten().any(|b| b.get("__type").and_then(Json::as_str) == Some(how))
}

/// Half the width of the first record of the family that flies along a line.
fn missile(family: &[Spell]) -> Option<f64> {
    let line = family.iter().filter(|s| cast_type(s) == ALONG_A_LINE && behaves(s, "CastOnHit"));
    line.filter_map(|s| s.field("mMissileSpec")?.get("mMissileWidth")?.as_f64()).find(|half| *half >= THINNEST)
}

// Bolts that find their own way: the champion points where it goes, not what they hit.
fn homing(family: &[Spell]) -> bool {
    family.iter().any(|s| {
        let movement = s.field("mMissileSpec").and_then(|spec| spec.get("movementComponent"));
        let tracks = movement.is_some_and(|m| m.get("mTracksTarget").and_then(Json::as_bool).unwrap_or(true));
        // The trail behind a dash flies too, and hits nobody.
        cast_type(s) == AT_A_UNIT && tracks && !s.name.ends_with("Trail") && !s.name.ends_with("SpellPassive")
    })
}

/// Whether it goes off around its caster instead of flying anywhere.
pub fn opens_around(spell: Spell) -> bool {
    cast_type(&spell) == ALL_AROUND
}

/// Whether it is sent to a place or along a direction.
pub fn pointed(spell: Spell) -> bool {
    !opens_around(spell) && spell.targeting().is_some_and(|by| POINTED.contains(&by))
}

/// A dash is pointed somewhere too, but what it throws may find its own way.
pub fn throws_homing(family: &[Spell]) -> bool {
    homing(family) && missile(family).is_none()
}

fn named(family: &[Spell], word: &str, but: &[&str]) -> Option<f64> {
    let values = family.iter().flat_map(|spell| spell.data_names().map(move |name| (spell, name)));
    values
        .filter_map(|(spell, name)| {
            let lower = name.to_ascii_lowercase();
            if !lower.contains(word) || but.iter().any(|other| lower.contains(other)) {
                return None;
            }
            let value = spell.data(name)?;
            let size = value.get(1).or(value.first()).copied()?;
            Some(if lower.contains("halfwidth") { 2.0 * size } else { size })
        })
        .find(|size| *size > 0.0)
}

/// The radius of what lands on the ground, where the game gives one.
fn radius(family: &[Spell]) -> Option<f64> {
    let shown = family.first()?.list("castRadius");
    let shown = shown.get(1).or(shown.first()).copied();
    let shown = shown.filter(|radius| RADII.contains(radius) && !UNSET_RADII.contains(radius));
    let said = |word| named(family, word, &OTHER_RADII).filter(|radius| RADII.contains(radius));
    said("radius").or_else(|| said("aoesize")).or(shown)
}

/// The one radius a spell names, with nothing said of what it is for: it is the spell's own.
fn own_radius(spell: &Spell) -> Option<f64> {
    let name = spell.data_names().find(|name| ["radius", "aoeradius"].contains(&name.to_ascii_lowercase().as_str()))?;
    let value = spell.data(name)?;
    value.get(1).or(value.first()).copied().filter(|radius| RADII.contains(radius))
}

/// How far around the champion, or the place it is put on, a spell helps allies; how wide it is
/// where it goes along a line. Nothing for what reaches the whole map.
pub fn helped_within(family: &[Spell], target: Target) -> Option<f64> {
    let spell = family.first()?;
    let around = matches!(spell.targeting(), None | Some("Self" | "SelfAoe"));
    let reach = || super::numbers::range(*spell).filter(|range| around && *range >= *RADII.start());
    let found = match target {
        Target::Line => line(family),
        Target::Cone => None,
        _ => own_radius(spell).or_else(|| named(family, "aurarange", &[])).or_else(reach).or_else(|| radius(family)),
    };
    found.map(round)
}

/// A spell pointed at a place that has no radius there sends something along the line to it, or
/// opens towards it. One aimed there whose values name a radius of effect bursts around the place,
/// however narrow what flies to it is.
pub fn shape(family: &[Spell], target: Target) -> Target {
    let placed = family.first().is_some_and(|spell| spell.targeting() == Some("Location"));
    if target == Target::Line && placed && named(family, "effectradius", &OTHER_RADII).is_some() {
        Target::Area
    } else if target != Target::Area || radius(family).is_some() {
        target
    } else if line(family).is_some() {
        Target::Line
    } else if family.first().is_some_and(|spell| cone(spell, None).is_some()) {
        Target::Cone
    } else {
        target
    }
}

fn line(family: &[Spell]) -> Option<f64> {
    let drawn = || family.first()?.number("mLineWidth").filter(|half| *half >= THINNEST);
    let flies = || missile(family).or_else(drawn).map(|half| 2.0 * half);
    named(family, "width", &OTHER_WIDTHS).or_else(flies)
}

/// How wide a cone is halfway along.
fn cone(spell: &Spell, range: Option<f64>) -> Option<f64> {
    let half = spell.number("castConeAngle").filter(|half| *half > 0.0)?;
    let far = range.or_else(|| spell.number("castConeDistance"))?;
    Some(far * half.min(WIDEST_HALF_ANGLE).to_radians().tan())
}

/// The whole width of a line, the radius of an area, the width of a cone halfway along.
pub fn width(family: &[Spell], target: Target, range: Option<f64>) -> Option<f64> {
    let spell = family.first()?;
    let found = match target {
        Target::Line => line(family),
        // Shots fired one by one into a cone are lines.
        Target::Cone => cone(spell, range).or_else(|| line(family)),
        _ => radius(family),
    };
    found.filter(|size| *size > 0.0).map(round)
}
