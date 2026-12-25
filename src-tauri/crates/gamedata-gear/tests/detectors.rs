//! What the detectors point at.

mod common;

use common::gear;

#[test]
fn the_recorded_items_raise_no_alarm_about_missing_effects_or_stats() {
    let alarms = ["left no piece", "implausible", "on the client", "not on the client", "holds no record"];
    let (_, findings) = gear();
    let raised: Vec<_> = findings.iter().filter(|f| alarms.iter().any(|a| f.what.contains(a))).collect();
    assert!(raised.is_empty(), "{raised:?}");
}
