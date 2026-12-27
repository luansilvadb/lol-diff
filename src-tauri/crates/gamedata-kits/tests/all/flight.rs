//! How fast what a key throws flies and how far it gets, from the records of the game.

use super::common::{ability, kit};
use gamedata::kit::Slot;

fn speed(champion: &str, slot: Slot) -> Option<f64> {
    ability(&kit(champion), slot).missile_speed
}

#[test]
fn a_speed_every_record_carries_is_no_speed() {
    assert_eq!(speed("blitzcrank", Slot::R), None);
}

#[test]
fn an_ultimate_the_shown_range_cuts_short_reaches_all_of_it() {
    assert_eq!(ability(&kit("azir"), Slot::R).range, Some(400.0));
}

#[test]
fn speed_values_come_from_the_ability_or_champion_data() {
    assert_eq!(speed("nunu", Slot::W), Some(510.0));
}
