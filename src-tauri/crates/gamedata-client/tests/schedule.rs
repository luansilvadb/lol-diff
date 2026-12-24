//! When to look again.

use std::time::Duration;

use gamedata_client::Schedule;

fn minutes(wait: Duration) -> u64 {
    wait.as_secs() / 60
}

#[test]
fn an_hour_after_success_and_from_five_minutes_doubling_up_to_an_hour_after_failures() {
    let mut schedule = Schedule::default();
    assert_eq!(minutes(schedule.after(true)), 60);
    let failing: Vec<u64> = (0..7).map(|_| minutes(schedule.after(false))).collect();
    assert_eq!(failing, [5, 10, 20, 40, 60, 60, 60]);
    assert_eq!(minutes(schedule.after(true)), 60);
    assert_eq!(minutes(schedule.after(false)), 5);
}

#[test]
fn with_no_base_from_thirty_seconds_doubling_up_to_five_minutes() {
    let mut schedule = Schedule::default();
    let waits: Vec<u64> = (0..6).map(|_| schedule.without_base().as_secs()).collect();
    assert_eq!(waits, [30, 60, 120, 240, 300, 300]);
    assert_eq!(minutes(schedule.after(true)), 60);
    assert_eq!(schedule.without_base().as_secs(), 30);
}
