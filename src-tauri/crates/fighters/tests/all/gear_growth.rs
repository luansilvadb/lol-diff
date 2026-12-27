use combat::{DamageType, Effect, PacketEffect};
use fighters::{prepare, worth, Person, Sheets};
use gamedata::kit::{Formula, Hit, HitKind, Slot, Term, Timing, When};

use super::common;

fn hit(kind: HitKind, formula: Formula, source: &str, timing: Timing) -> Hit {
    Hit {
        kind,
        formula,
        timing,
        when: When::Always,
        count: 1.0,
        on_hit: false,
        crit: false,
        magic_only: false,
        below: None,
        seconds: None,
        replaces_attack: false,
        on_attack: false,
        source: source.into(),
        ranks_of: None,
    }
}

fn flat(amount: f64) -> Formula {
    Formula { terms: vec![Term { coef: vec![amount], level: Vec::new(), factors: Vec::new() }], ..Formula::default() }
}

fn burn_radius(made: &combat::Fighter) -> f64 {
    made.effects.iter().find_map(|effect| match effect {
        Effect::Burn { seconds, .. } => Some(seconds * 340.0),
        _ => None,
    }).expect("Hatefog burns")
}

#[test]
fn hatefog_radius_uses_damage_of_the_ultimate_instance() {
    let made = common::fighter(&common::at_11("Malphite"), &["Malignance"]);
    let ultimate = &made.abilities[3];
    let packet = ultimate.packets.iter().find(|packet| {
        packet.aim == combat::Aim::Enemy && matches!(packet.effect, PacketEffect::Damage(_))
    }).expect("Malphite R damages");
    let kind = match packet.effect {
        PacketEffect::Damage(DamageType::Physical) => DamageType::Physical,
        PacketEffect::Damage(DamageType::Magic) => DamageType::Magic,
        PacketEffect::Damage(DamageType::True) => DamageType::True,
        _ => unreachable!(),
    };
    let raw = worth(&packet.amount, &made.stats, &common::target());
    let damage = match kind {
        DamageType::Physical => raw * combat::mitigation::multiplier(80.0),
        DamageType::Magic => raw * combat::mitigation::multiplier(50.0),
        DamageType::True => raw,
    };
    common::close(burn_radius(&made), 250.0 + 2.0_f64.powf(damage / 100.0));
}

/// The burning ground of Anivia with Malignance, had her ultimate dealt its damage this way.
fn radius_with(hit: Hit) -> f64 {
    let (champions, mut kits) = common::read_kits();
    let ultimate = kits.get_mut("anivia").expect("Anivia's kit").abilities.iter_mut()
        .find(|ability| ability.slot == Slot::R).expect("Anivia R");
    ultimate.hits = vec![hit];
    let sheets = Sheets::new(&champions, kits, common::read_gear());
    let person = Person { champion: "Anivia".into(), level: 11, ..Person::default() };
    let made = prepare(&sheets, &person).expect("Anivia's sheet").with(&[(3118, 0.0)]);
    burn_radius(&made)
}

/// The radius of the zone that damage of this much, before resistance, puts down.
fn radius_of(damage: f64) -> f64 {
    250.0 + 2.0_f64.powf(damage * combat::mitigation::multiplier(50.0) / 100.0)
}

#[test]
fn repeated_ultimate_hits_size_the_zone_from_one_tick() {
    let timing = Timing::Every { interval: 1.0, seconds: Some(flat(4.0)) };
    // Even if this is an average fight's best-case branch, a zone made by a landed tick sees it whole.
    let tick = Hit { when: When::AtBest, ..hit(HitKind::Magic, flat(600.0), "test tick", timing) };
    common::close(radius_with(tick), radius_of(600.0));
}

#[test]
fn an_amount_dealt_over_a_while_sizes_the_zone_by_one_of_its_ticks() {
    // Over 5 s there are ten ticks of half a second.
    let whole = hit(HitKind::Magic, flat(6000.0), "test whole", Timing::Over(flat(5.0)));
    common::close(radius_with(whole), radius_of(600.0));
}

#[test]
fn an_ultimate_without_damage_does_not_make_hatefog() {
    let made = common::fighter(&common::at_11("Soraka"), &["Malignance"]);
    assert!(!made.effects.iter().any(|effect| matches!(effect, Effect::Burn { .. })));
}
