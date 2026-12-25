//! One recorded item per kind of defensive or helping piece.

mod common;

use common::{at, close, first_hit, item, piece};
use gamedata::gear::{DamageFilter, Effect, On, Refunded, Trigger};
use gamedata::kit::{BoostStat, ControlKind, StateKind};

#[test]
fn damage_reduction_of_attacks_and_of_critical_strikes() {
    let Effect::Mitigate(plating) = &piece(&item(3047).pieces, "Plating").effects[0] else { panic!() };
    assert_eq!((plating.of, plating.flat), (DamageFilter::Attacks, false));
    let Effect::Mitigate(crits) = &piece(&item(3143).pieces, "Resilience").effects[0] else { panic!() };
    assert_eq!(crits.of, DamageFilter::Crits);
    close(at(&crits.amount, 1), 0.3);
}

#[test]
fn flat_damage_reduction_with_its_cap() {
    let Effect::Mitigate(solid) = &piece(&item(3082).pieces, "Rock Solid").effects[0] else { panic!() };
    assert!(solid.flat);
    assert_eq!(solid.at_most, Some(0.2));
}

#[test]
fn shield_at_low_health_with_a_cooldown() {
    let lifeline = piece(&item(3053).pieces, "Lifeline");
    assert_eq!(lifeline.trigger, Trigger::LowHealth { below: 0.3 });
    close(at(lifeline.cooldown.as_ref().expect("cooldown"), 1), 90.0);
    close(at(&first_hit(lifeline).formula, 1), 600.0);
}

#[test]
fn stasis_spell_shield_and_revival() {
    let stop = piece(&item(3157).pieces, "Time Stop");
    assert!(stop.active);
    assert!(matches!(&stop.effects[0], Effect::State(state) if state.kind == StateKind::Stasis));
    let annul = piece(&item(3102).pieces, "Annul");
    assert!(matches!(&annul.effects[0], Effect::State(state) if state.kind == StateKind::SpellShield));
    let rebirth = piece(&item(3026).pieces, "Rebirth");
    assert_eq!(rebirth.trigger, Trigger::Lethal);
    assert!(matches!(rebirth.effects[0], Effect::Revive { delay, .. } if delay == 4.0));
}

#[test]
fn slow_and_speed() {
    let frost = piece(&item(3116).pieces, "Rimefrost");
    assert!(matches!(&frost.effects[0], Effect::Control(c) if c.kind == ControlKind::Slow));
    let step = piece(&item(3142).pieces, "Wraith Step");
    assert!(matches!(&step.effects[0], Effect::Boost(b) if b.stat == BoostStat::MoveSpeed));
    assert!(step.ranged.is_some());
}

#[test]
fn an_aura_around_the_owner() {
    let caress = piece(&item(3110).pieces, "Winter's Caress");
    assert_eq!((caress.on, caress.radius), (On::Around, Some(700.0)));
}

#[test]
fn stacks_from_being_immobilized_not_from_immobilizing() {
    let pieces = &item(4401).pieces;
    assert!(pieces.iter().any(|p| p.trigger == Trigger::Immobilized));
    assert!(pieces.iter().all(|p| p.trigger != Trigger::Immobilize));
}

#[test]
fn healing_and_empowering_allies() {
    let intervention = piece(&item(3107).pieces, "Intervention");
    assert_eq!((intervention.on, intervention.range), (On::Allies, Some(5500.0)));
    let sanctify = piece(&item(3504).pieces, "Sanctify");
    assert_eq!(sanctify.trigger, Trigger::Support);
    // The damage on every attack is only lent for a while.
    assert!(sanctify.effects.iter().any(|e| matches!(e, Effect::Lasting { seconds, .. } if *seconds == 6.0)));
}

#[test]
fn cooldowns_cut_by_attacking_and_by_taking_down() {
    let navori = piece(&item(6675).pieces, "Transcendence");
    assert!(matches!(&navori.effects[0], Effect::Refund(r) if r.what == Refunded::BasicAbilities));
    let flux = piece(&item(6696).pieces, "Flux");
    assert_eq!(flux.trigger, Trigger::Takedown);
    assert!(matches!(&flux.effects[0], Effect::RefundTotal { what: Refunded::Ultimate, .. }));
}

#[test]
fn an_active_with_cooldown() {
    let rocket = piece(&item(3152).pieces, "Supersonic");
    assert!(rocket.active);
    close(at(rocket.cooldown.as_ref().expect("cooldown"), 1), 50.0);
}
