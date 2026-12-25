//! Values that grow with the champion's level, listed for levels 1 to 20.

use serde_json::Value as Json;

pub const LEVELS: u64 = 20;
/// The level the game's two-point curves end at; past it they keep their pace.
const CURVE_END: f64 = 18.0;

fn number(node: &Json, key: &str) -> f64 {
    node.get(key).and_then(Json::as_f64).unwrap_or(0.0)
}

/// A start, a step per level, and breakpoints that change the step or add once. A breakpoint
/// that names no step stops the growth: the game writes only what differs from zero.
pub fn steps(first: f64, step: f64, breaks: &[(u64, Option<f64>, f64)]) -> Vec<f64> {
    let (mut value, mut step) = (first, step);
    let mut levels = vec![first];
    for level in 2..=LEVELS {
        let here = breaks.iter().filter(|(at, ..)| *at == level);
        if here.clone().next().is_some() {
            step = here.clone().filter_map(|(_, next, _)| *next).next().unwrap_or(0.0);
        }
        value += step + here.map(|(.., once)| once).sum::<f64>();
        levels.push(value);
    }
    levels
}

pub fn breakpoints(node: &Json) -> Vec<f64> {
    let breaks = node.get("mBreakpoints").and_then(Json::as_array).map_or(&[][..], Vec::as_slice);
    let breaks: Vec<_> = breaks
        .iter()
        .map(|b| {
            let level = b.get("mLevel").and_then(Json::as_u64).unwrap_or(0);
            let step = b.get("mBonusPerLevelAtAndAfter").and_then(Json::as_f64);
            (level, step, number(b, "mAdditionalBonusAtThisLevel"))
        })
        .collect();
    steps(number(node, "mLevel1Value"), number(node, "mInitialBonusPerLevel"), &breaks)
}

/// From `start` at level 1 to `end` at level 18: straight, or along the curve stats grow on.
pub fn between(start: f64, end: f64, like_stats: bool, past_end: bool) -> Vec<f64> {
    let growth = |level: f64| {
        let steps = level - 1.0;
        if like_stats {
            steps * (0.7025 + 0.0175 * steps)
        } else {
            steps
        }
    };
    (1..=LEVELS)
        .map(|level| {
            let level = if past_end { level as f64 } else { (level as f64).min(CURVE_END) };
            start + (end - start) * growth(level) / growth(CURVE_END)
        })
        .collect()
}

pub fn interpolation(node: &Json) -> Vec<f64> {
    let flag = |key: &str, default: bool| node.get(key).and_then(Json::as_bool).unwrap_or(default);
    between(
        number(node, "mStartValue"),
        number(node, "mEndValue"),
        flag("mScaleByStatProgressionMultiplier", false),
        flag("mScalePastDefaultMaxLevel", true),
    )
}

/// The older part that lists a value per level, level 0 first.
pub fn listed(node: &Json) -> Option<Vec<f64>> {
    let values = node.get("values")?.as_array()?;
    let values: Vec<f64> = values.iter().filter_map(Json::as_f64).skip(1).take(LEVELS as usize).collect();
    (!values.is_empty()).then_some(values)
}
