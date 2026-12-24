//! Values that grow with the champion's level, from level 1 to 18.

use serde_json::Value as Json;

use super::amount::Span;

const LAST_LEVEL: u64 = 18;

fn number(node: &Json, key: &str) -> f64 {
    node.get(key).and_then(Json::as_f64).unwrap_or(0.0)
}

/// A start value, a step per level, and breakpoints that change the step or add once.
pub(super) fn breakpoints(node: &Json) -> Span {
    let first = number(node, "mLevel1Value");
    let mut step = number(node, "mInitialBonusPerLevel");
    let breaks: &[Json] = node.get("mBreakpoints").and_then(Json::as_array).map_or(&[], Vec::as_slice);
    let mut value = first;
    for level in 2..=LAST_LEVEL {
        let here = breaks.iter().filter(|at| at.get("mLevel").and_then(Json::as_u64) == Some(level));
        for at in here.clone() {
            if let Some(next) = at.get("mBonusPerLevelAtAndAfter").and_then(Json::as_f64) {
                step = next;
            }
        }
        value += step;
        value += here.map(|at| number(at, "mAdditionalBonusAtThisLevel")).sum::<f64>();
    }
    Span { from: first, to: value }
}

/// A straight line from the value at level 1 to the value at level 18.
pub(super) fn interpolation(node: &Json) -> Span {
    Span { from: number(node, "mStartValue"), to: number(node, "mEndValue") }
}
