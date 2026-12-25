//! Who can walk out of an ability, who gets what it gives and where it takes the champion.

mod common;

use common::{ability, kit};
use gamedata::kit::{Kit, LeapTo, Slot, Target, Whom};

fn whom(kit: &Kit, slot: Slot, what: &str) -> Whom {
    ability(kit, slot).whom(what)
}

#[test]
fn a_line_is_aimed_and_as_wide_as_what_flies() {
    let morgana = kit("morgana");
    let bind = ability(&morgana, Slot::Q);
    assert!(bind.aimed);
    assert_eq!((bind.target, bind.width), (Target::Line, Some(140.0)));
}

#[test]
fn what_is_clicked_on_or_harms_nobody_is_not_aimed() {
    // His dash onto a unit, and a gust that only stops what flies.
    let yasuo = kit("yasuo");
    assert!(ability(&yasuo, Slot::Q).aimed);
    for slot in [Slot::W, Slot::E, Slot::R] {
        assert!(!ability(&yasuo, slot).aimed, "{slot:?}");
        assert_eq!(ability(&yasuo, slot).width, None, "{slot:?}");
    }
    // A shield thrown along a line is for friends.
    assert!(!ability(&kit("lux"), Slot::W).aimed);
}

#[test]
fn a_shield_says_who_it_is_for() {
    assert_eq!(whom(&kit("lux"), Slot::W, "TotalShieldTT"), Whom::Team);
    let morgana = kit("morgana");
    assert_eq!(whom(&morgana, Slot::E, "TotalShieldStrength"), Whom::AllyOrSelf);
    assert_eq!(whom(&morgana, Slot::E, "CcImmune"), Whom::AllyOrSelf);
    // The resistances go to the ally and to himself.
    let braum = kit("braum");
    assert_eq!(whom(&braum, Slot::W, "Armor"), Whom::Both);
    // What names no ally is the champion's own.
    assert_eq!(whom(&kit("aatrox"), Slot::P, "anything"), Whom::Caster);
}

#[test]
fn swallowing_a_friend_or_an_enemy_are_two_uses_of_one_key() {
    let tahm = kit("tahmkench");
    let devour = ability(&tahm, Slot::R);
    assert!(devour.either);
    assert_eq!(devour.whom("TotalShield"), Whom::OtherAlly);
    assert!(!ability(&tahm, Slot::Q).either);
}

#[test]
fn a_dash_says_what_it_is_good_for() {
    let to = |champion: &str, slot| ability(&kit(champion), slot).dash.map(|leap| leap.to);
    assert_eq!(to("braum", Slot::W), Some(LeapTo::Ally));
    assert_eq!(to("yasuo", Slot::E), Some(LeapTo::Enemy));
    assert_eq!(to("riven", Slot::E), Some(LeapTo::Free));
}
