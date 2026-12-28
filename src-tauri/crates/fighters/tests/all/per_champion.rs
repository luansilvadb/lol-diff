//! A wait the words give to each champion runs apart for each one, in the effect that comes of it.

use combat::{Effect, Fighter};

use super::common::{at_11, fighter};

/// The waits of what is set off once on every enemy, shortest first.
fn each(made: &Fighter) -> Vec<f64> {
    let mut waits: Vec<f64> = made
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Triggered { does, .. } if does.per_target => Some(does.cooldown),
            _ => None,
        })
        .collect();
    waits.sort_by(f64::total_cmp);
    waits
}

#[test]
fn heartsteel_and_sundered_sky_wait_apart_for_each_champion() {
    let made = fighter(&at_11("Sett"), &["Heartsteel", "Sundered Sky"]);
    assert_eq!(each(&made), [10.0, 30.0]);
}

#[test]
fn qiyana_s_first_blow_waits_apart_for_each_champion() {
    assert_eq!(each(&fighter(&at_11("Qiyana"), &[])), [25.0]);
}

#[test]
fn a_cooldown_of_the_holder_s_own_stays_one() {
    assert!(each(&fighter(&at_11("Sett"), &["Sterak's Gage"])).is_empty());
}
