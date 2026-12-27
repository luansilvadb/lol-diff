//! Who can walk out of an ability, who gets what it gives and where it takes the champion.

mod common;

use common::{ability, kit};
use gamedata::kit::{HitKind, Kit, LeapTo, Mechanic, Slot, Target, Timing, Trigger, Whom};

fn whom(kit: &Kit, slot: Slot, what: &str) -> Whom {
    ability(kit, slot).whom(what)
}

#[test]
fn a_line_is_aimed_and_as_wide_as_what_flies() {
    let morgana = kit("morgana");
    let bind = ability(&morgana, Slot::Q);
    assert!(bind.aimed);
    // It binds the first enemy it meets, and only that one.
    assert_eq!((bind.target, bind.width), (Target::Single, Some(140.0)));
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
    // "K'Sante gains a shield ... an ally also gains the shield": both, and his own when alone.
    let ksante = kit("ksante");
    let shield = ability(&ksante, Slot::E).hits.iter().find(|hit| hit.kind == HitKind::Shield).expect("a shield");
    assert_eq!(whom(&ksante, Slot::E, &shield.source), Whom::Both);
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

#[test]
fn what_opens_around_the_caster_is_an_area_and_not_aimed() {
    // The game gives a range and a direction to this one too; its kind of cast says it opens around.
    let skarner = kit("skarner");
    let quake = ability(&skarner, Slot::W);
    assert_eq!((quake.target, quake.aimed), (Target::Area, false));
    // The one that is thrown stays a line to step out of.
    assert!(ability(&skarner, Slot::R).aimed);
}

#[test]
fn help_for_several_says_how_far_around_and_how_late() {
    let taric = kit("taric");
    let radiance = ability(&taric, Slot::R);
    assert_eq!((radiance.width, radiance.lands_after), (Some(400.0), Some(2.5)));
    assert_eq!(ability(&taric, Slot::Q).lands_after, None);
    // Along a line, how wide the line is.
    assert!(ability(&kit("lux"), Slot::W).width.is_some());
}

#[test]
fn what_goes_off_with_the_attack_is_told_from_what_lands_with_it() {
    // "When Lulu attacks, Pix fires three bolts": the bolts leave whether or not the attack lands.
    let of = |champion: &str| {
        let kit = kit(champion);
        let hits = ability(&kit, Slot::P).hits.iter();
        hits.filter(|hit| hit.timing == Timing::PerAttack).map(|hit| hit.on_attack).collect::<Vec<bool>>()
    };
    assert_eq!(of("lulu"), [true]);
    assert!(of("aatrox").iter().chain(&of("diana")).all(|on_attack| !on_attack));
}

#[test]
fn what_no_file_gives_a_reach_does_not_hit_from_anywhere() {
    // Around her for as long as it takes, and no record says how far.
    let taric = kit("taric");
    assert_eq!(ability(&taric, Slot::R).range, Some(400.0));
    // It changes only his own next attacks: they go as far as he attacks.
    assert_eq!(ability(&kit("darius"), Slot::W).range, Some(300.0));
}

/// What goes on to those beside the target: on what, whom, and the values it deals.
fn beside(champion: &str) -> Vec<(Vec<Trigger>, u8, Target, Vec<String>)> {
    let spreads = |mechanic: Mechanic| match mechanic {
        Mechanic::Spreads { on, every, over, hits, .. } => {
            Some((on, every, over, hits.iter().map(|hit| hit.source.clone()).collect()))
        }
        _ => None,
    };
    kit(champion).mechanics.into_iter().filter_map(spreads).collect()
}

#[test]
fn what_goes_on_past_the_target_is_said_apart_from_what_the_target_takes() {
    // Her missiles split among those around; his shots go to the closest one, and only his legs reach more.
    for (champion, slot) in [("kaisa", Slot::Q), ("urgot", Slot::W)] {
        assert_eq!(ability(&kit(champion), slot).target, Target::Single, "{champion}");
        assert_eq!(beside(champion).len(), 1, "{champion}");
    }
    // The sweep of Nunu is for the others only: it left the sheet of the passive.
    let cleave = vec!["CleaveDamage".to_string()];
    assert_eq!(beside("nunu"), vec![(vec![Trigger::Attack], 1, Target::Cone, cleave.clone())]);
    assert!(ability(&kit("nunu"), Slot::P).hits.iter().all(|hit| hit.source != "CleaveDamage"));
    // Diana's third attack is for the target as well.
    assert_eq!(beside("diana"), vec![(vec![Trigger::Attack], 3, Target::Area, cleave)]);
}

#[test]
fn tahm_kench_keeps_more_of_the_damage_in_a_crowd() {
    let more = kit("tahmkench").mechanics.into_iter().find_map(|mechanic| match mechanic {
        Mechanic::KeepsMore { slot, within, seconds, .. } => Some((slot, within, seconds)),
        _ => None,
    });
    assert_eq!(more, Some((Slot::E, 2400.0, 2.5)));
}
