//! A base stat that reads as zero for nearly every champion is a source read wrong, however sound
//! each record looks.

mod common;

use gamedata_publisher::report::Outcome;
use gamedata_publisher::validate::STAT_ZEROED;
use serde_json::json;

use common::*;

// Twenty champions: fewer say nothing about a share.
fn roster(name: &str) -> Robot {
    let mut robot = Robot::new(name);
    robot.edit(|world| (10..20).for_each(|n| world.add_champion(n)));
    robot
}

// The first `count` champions gain no attack damage with levels.
fn flatten(world: &mut World, count: usize) {
    for champion in world.champions.values_mut().take(count) {
        champion["stats"]["damagePerLevelModifiable"] = json!(0);
    }
}

fn told(robot: &Robot) -> bool {
    robot.codes().iter().any(|code| code == STAT_ZEROED)
}

#[test]
fn a_stat_lost_by_nearly_everyone_holds_the_build_until_approved() {
    let mut robot = roster("zeroed");
    assert_eq!(robot.check(), Outcome::Published);
    robot.edit(|world| flatten(world, 19));
    robot.later(1);
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, Some(1), true));
    let reason = report.reasons.iter().find(|reason| reason.code == STAT_ZEROED).unwrap();
    assert_eq!(reason.detail, "attackdamageperlevel is zero for 19 of 20 champions");
    assert_eq!(robot.approve().unwrap().release, Some(2));
    // Published with it: what comes after is not held for the same.
    robot.edit(|world| world.price(1001, 310));
    robot.later(1);
    assert_eq!(robot.check(), Outcome::Published);
}

#[test]
fn nine_champions_in_ten_are_the_limit() {
    let mut robot = roster("zeroed-limit");
    robot.check();
    robot.edit(|world| flatten(world, 18));
    robot.later(1);
    robot.check();
    assert!(!told(&robot), "{:?}", robot.codes());
}

#[test]
fn the_first_publication_is_held_too() {
    let mut robot = roster("zeroed-first");
    robot.edit(|world| flatten(world, 20));
    let report = robot.try_check().unwrap();
    assert_eq!((report.outcome, report.release, report.approvable), (Outcome::Held, None, true));
    let codes: Vec<&str> = report.reasons.iter().map(|reason| reason.code.as_str()).collect();
    assert_eq!(codes, [STAT_ZEROED]);
    assert_eq!(robot.approve().unwrap().release, Some(1));
}
