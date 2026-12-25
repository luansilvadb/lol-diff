//! Each mark of a tooltip becomes the right kind of thing, with the numbers the wiki shows.

mod common;

use common::{ability, at, close, hit, kit};
use gamedata::kit::{BoostStat, ControlKind, HitKind, Slot, StateKind, Timing, When};

#[test]
fn magic_physical_and_true_damage() {
    let lux = kit("lux");
    let laser = hit(ability(&lux, Slot::R), "TotalDamage");
    assert_eq!(laser.kind, HitKind::Magic);
    // 300 + 120% AP at rank 1.
    close(at(&laser.formula, 1, 6), 300.0 + 120.0);

    let draven = kit("draven");
    let axes = hit(ability(&draven, Slot::R), "RCalculatedDamage");
    assert_eq!((axes.kind, axes.count), (HitKind::Physical, 2.0));
    close(at(&axes.formula, 3, 16), 400.0 + 1.5 * 50.0);

    let darius = kit("darius");
    let execute = hit(ability(&darius, Slot::R), "Damage");
    assert_eq!(execute.kind, HitKind::True);
    close(at(&execute.formula, 1, 6), 125.0 + 0.75 * 50.0);
}

#[test]
fn healing_and_shields() {
    let morgana = kit("morgana");
    let shield = hit(ability(&morgana, Slot::E), "TotalShieldStrength");
    assert_eq!(shield.kind, HitKind::Shield);
    assert!(shield.magic_only, "Black Shield takes magic damage only");
    close(at(&shield.formula, 5, 18), 320.0 + 0.7 * 100.0);
    assert!(ability(&morgana, Slot::E).states.iter().any(|s| s.kind == StateKind::CcImmune));

    let tryndamere = kit("tryndamere");
    let heal = hit(ability(&tryndamere, Slot::Q), "BaseHeal");
    assert_eq!((heal.kind, heal.when), (HitKind::Heal, When::Always));
    close(at(&heal.formula, 1, 1), 30.0 + 0.3 * 100.0);
    // Each attack leaves seven points of fury: 0.5 more for each of them, and 1.2% of ability power.
    let fury = hit(ability(&tryndamere, Slot::Q), "HealPerFury*7");
    assert_eq!((fury.when, &fury.timing), (When::Always, &Timing::PerStack));
    close(at(&fury.formula, 1, 1), 7.0 * (0.5 + 0.012 * 100.0));
    // What a full bar gives is the best case, not what he always has.
    assert_eq!(hit(ability(&tryndamere, Slot::Q), "MaximumHeal").when, When::AtBest);
}

#[test]
fn control_with_its_duration_by_rank() {
    let morgana = kit("morgana");
    let root = &ability(&morgana, Slot::Q).controls[0];
    assert_eq!(root.kind, ControlKind::Root);
    close(at(&root.duration, 1, 1), 2.0);
    close(at(&root.duration, 5, 18), 3.0);

    let braum = kit("braum");
    let knockup = ability(&braum, Slot::R).controls.iter().find(|c| c.kind == ControlKind::KnockUp);
    let knockup = knockup.expect("the ultimate knocks up");
    close(at(knockup.longest.as_ref().expect("longer by distance"), 3, 16), 2.0);
}

#[test]
fn a_displacement_without_a_time_is_said_so() {
    let azir = kit("azir");
    let soldiers = ability(&azir, Slot::R);
    let push = soldiers.controls.iter().find(|c| c.kind == ControlKind::KnockBack).expect("a push");
    assert!(push.duration.terms.is_empty());
    assert!(soldiers.unresolved.iter().any(|u| u.what == "control KnockBack"));
}

#[test]
fn damage_over_time_and_each_second() {
    let swain = kit("swain");
    let ravens = hit(ability(&swain, Slot::R), "DamageCalc");
    assert!(matches!(ravens.timing, Timing::Every { interval, .. } if interval == 1.0));
    close(at(&ravens.formula, 1, 6), 15.0 + 0.04 * 100.0);
}

#[test]
fn bonuses_and_states() {
    let draven = kit("draven");
    let rush = ability(&draven, Slot::W);
    let haste = rush.boosts.iter().find(|b| b.stat == BoostStat::AttackSpeed).expect("attack speed");
    close(at(&haste.amount, 1, 1), 0.2);

    let tryndamere = kit("tryndamere");
    let undying = ability(&tryndamere, Slot::R).states.iter().find(|s| s.kind == StateKind::Undying);
    close(at(undying.and_then(|s| s.seconds.as_ref()).expect("how long"), 1, 6), 5.0);

    let yasuo = kit("yasuo");
    let tornado = ability(&yasuo, Slot::Q).controls.iter().find(|c| c.kind == ControlKind::KnockUp);
    assert!(tornado.is_none(), "the knock up belongs to every third cast");
}
