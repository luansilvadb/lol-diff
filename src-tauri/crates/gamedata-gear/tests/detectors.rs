//! What the detectors point at.

mod common;

use common::gear;

#[test]
fn the_recorded_items_raise_no_alarm_about_missing_effects_or_stats() {
    let alarms = ["left no piece", "implausible", "on the client", "not on the client", "holds no record"];
    let hand = ["no longer says", "now quotes", "nothing fills"];
    let (_, findings) = gear();
    let every = alarms.iter().chain(&hand);
    let raised: Vec<_> = findings.iter().filter(|f| every.clone().any(|a| f.what.contains(a))).collect();
    assert!(raised.is_empty(), "{raised:?}");
}
