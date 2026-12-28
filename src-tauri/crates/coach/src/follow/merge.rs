//! One champion measured again takes its place among those measured before, which are not lost.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::verdict::Verdict;

/// The verdict of the lane a champion was asked about most.
fn verdict(lanes: &Value) -> Option<&str> {
    let asked = |lane: &&Value| lane["unproven"][0]["asked"].as_u64();
    let main = lanes.as_object()?.values().max_by_key(asked)?;
    main["verdict"].as_str()
}

fn counted(champions: &Map<String, Value>) -> BTreeMap<&str, usize> {
    let mut out: BTreeMap<&str, usize> = Verdict::ALL.iter().map(|one| (one.name(), 0)).collect();
    for found in champions.values().filter_map(verdict) {
        *out.entry(found).or_default() += 1;
    }
    out
}

/// `before` with the champions of `after` in the place of what it said of them. What it says of
/// everybody stays as it was measured, but for how many champions come to each verdict, and for how
/// far the short account agrees with the app, which is of the last `--whole`.
pub fn merged(mut before: Value, after: Value) -> Result<Value, String> {
    let wrong = || "what is there has no champions to keep".to_string();
    let Value::Object(mut after) = after else {
        return Err(wrong());
    };
    let Some(Value::Object(new)) = after.remove("champions") else {
        return Err(wrong());
    };
    let champions = before.get_mut("champions").and_then(Value::as_object_mut);
    let champions = champions.ok_or_else(wrong)?;
    champions.extend(new);
    let verdicts = serde_json::to_value(counted(champions)).map_err(|e| e.to_string())?;
    before["verdicts"] = verdicts;
    // Only where what is there was answered by the same engine: of another, it says nothing.
    if let Some(agreement) = after.remove("agreement") {
        if before.get("engine") == after.get("engine") {
            before["agreement"] = agreement;
        }
    }
    Ok(before)
}
