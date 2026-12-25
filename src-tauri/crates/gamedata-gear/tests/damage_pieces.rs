//! One recorded item per kind of damage piece.

mod common;

use common::{at, close, first_hit, item, piece};
use gamedata::gear::{Condition, Effect, On, RampBy, Trigger};
use gamedata::kit::{HitKind, Timing};

#[test]
fn damage_on_hit() {
    let sting = piece(&item(1043).pieces, "Sting");
    assert_eq!(sting.trigger, Trigger::Attack);
    let hit = first_hit(sting);
    assert!(hit.on_hit);
    close(at(&hit.formula, 1), 15.0);
}

#[test]
fn damage_after_a_cast_with_a_cooldown() {
    let blade = piece(&item(3057).pieces, "Spellblade");
    assert_eq!(blade.trigger, Trigger::AttackAfterCast { window: 10.0 });
    close(at(blade.cooldown.as_ref().expect("cooldown"), 1), 1.5);
    close(at(&first_hit(blade).formula, 1), 100.0);
}

#[test]
fn every_nth_attack_with_other_figures_for_ranged_owners() {
    let third = piece(&item(6672).pieces, "Bring It Down");
    assert_eq!(third.trigger, Trigger::NthAttack { every: 3 });
    close(at(&first_hit(third).formula, 1), 150.0);
    close(at(&first_hit(third.for_owner(true)).formula, 1), 120.0);
}

#[test]
fn damage_raised_by_a_condition() {
    let slayer = piece(&item(3036).pieces, "Giant Slayer");
    let Effect::Amplify(amplify) = &slayer.effects[0] else { panic!("{:?}", slayer.effects) };
    close(at(&amplify.amount, 1), 0.15);
    let ramp = amplify.ramp.expect("grows with the target");
    assert_eq!((ramp.by, ramp.to), (RampBy::TargetBonusHealth, 1500.0));
}

#[test]
fn execution() {
    let death = piece(&item(6676).pieces, "Death");
    let Effect::Execute { below } = &death.effects[0] else { panic!("{:?}", death.effects) };
    close(at(below, 1), 0.05);
}

#[test]
fn burning_a_share_of_the_targets_health() {
    let torment = piece(&item(6653).pieces, "Torment");
    let hit = first_hit(torment);
    assert_eq!(hit.kind, HitKind::Magic);
    assert!(matches!(&hit.timing, Timing::Over(seconds) if (at(seconds, 1) - 3.0).abs() < 1e-9));
}

#[test]
fn damage_around_the_owner() {
    let immolate = piece(&item(3068).pieces, "Immolate");
    assert_eq!((immolate.on, immolate.radius), (On::Around, Some(300.0)));
    close(at(&first_hit(immolate).formula, 1), 35.0);
}

#[test]
fn reflected_damage_and_healing_cut() {
    let thorns = piece(&item(3075).pieces, "Thorns");
    assert_eq!(thorns.trigger, Trigger::AttackTaken);
    assert!(thorns.effects.iter().any(|e| matches!(e, Effect::Grievous { amount, .. } if *amount == 0.4)));
}

#[test]
fn armor_reduced_by_stacks() {
    let carve = piece(&item(3071).pieces, "Carve");
    let Effect::Stacking(stacks) = &carve.effects[0] else { panic!("{:?}", carve.effects) };
    assert_eq!(stacks.max, 5);
    let Effect::Shred(shred) = &stacks.per_stack[0] else { panic!("{:?}", stacks.per_stack) };
    assert!(shred.percent);
    close(at(shred.armor.as_ref().expect("armor"), 1), 0.06);
}

#[test]
fn condition_on_the_owner_and_time_in_combat() {
    let colossal = piece(&item(3084).pieces, "Colossal Consumption");
    assert!(colossal.per_target);
    assert!(colossal.conditions.contains(&Condition::InCombat(3.0)));
}
