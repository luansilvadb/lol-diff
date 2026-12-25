//! Values that grow with the champion's level, listed for levels 1 to 20.

use serde_json::Value as Json;

const LEVELS: u32 = 20;
/// The level the game's two-point curves end at; past it they keep their pace.
const CURVE_END: f64 = 18.0;

fn number(node: &Json, key: &str) -> f64 {
    node.get(key).and_then(Json::as_f64).unwrap_or(0.0)
}

/// From `start` at level 1 to `end` at level 18, straight or along the curve stats grow on.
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
            let level = if past_end { f64::from(level) } else { f64::from(level).min(CURVE_END) };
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

/// A start, a step per level, and breakpoints that each set the step anew (none given is none)
/// and may add once.
pub fn breakpoints(node: &Json) -> Vec<f64> {
    let breaks = node.get("mBreakpoints").and_then(Json::as_array).map_or(&[][..], Vec::as_slice);
    let mut value = number(node, "mLevel1Value");
    let mut step = number(node, "mInitialBonusPerLevel");
    let mut levels = vec![value];
    for level in 2..=LEVELS {
        let mut once = 0.0;
        for b in breaks.iter().filter(|b| b.get("mLevel").and_then(Json::as_u64) == Some(u64::from(level))) {
            step = number(b, "mBonusPerLevelAtAndAfter");
            once += number(b, "mAdditionalBonusAtThisLevel");
        }
        value += step + once;
        levels.push(value);
    }
    levels
}

/// The older part that lists a value per level, level 0 first.
pub fn listed(node: &Json) -> Option<Vec<f64>> {
    let values = node.get("values")?.as_array()?;
    let values: Vec<f64> = values.iter().filter_map(Json::as_f64).skip(1).take(LEVELS as usize).collect();
    (!values.is_empty()).then_some(values)
}
