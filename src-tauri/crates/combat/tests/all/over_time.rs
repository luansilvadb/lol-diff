//! What goes on for a while: the life that damage over time steals, as it is cast and later, and the
//! health a key takes of its own caster by the second, which what it gives back counts.

use combat::{
    simulate_explained, Ability, Aim, DamageType, Delivery, Formula, GivesBack, Packet, PacketEffect, Scene, Source,
};

use super::common::{body, bolt, dummy::dummy};

/// Damage one with `key` alone deals to a dummy, the health it gets for itself meanwhile and the
/// uses it makes of the key.
fn fought(key: Ability, life_steal: f64) -> (f64, f64, f64) {
    let mut mine = body(20_000.0);
    mine.stats.life_steal = life_steal;
    mine.abilities = vec![key];
    let (outcome, parts) = match simulate_explained(Scene::TeamFight, &[mine], &[dummy()]) {
        Ok(found) => found,
        Err(error) => panic!("{error}"),
    };
    let own = parts.iter().filter(|part| part.mine && part.fighter == 0 && part.source == Source::Sustain);
    let mine = &outcome.mine[0];
    (mine.damage_dealt, own.map(|part| part.aid).sum(), mine.casts)
}

/// Health stolen for each point of damage of a key that deals it over `seconds`.
fn stolen_back(seconds: f64) -> f64 {
    let mut key = bolt(DamageType::Physical, 1000.0, 12.0, 10_000.0);
    key.cast_time = 0.0;
    key.life_steal = 1.0;
    key.packets[0].delivery = Delivery::OverTime { seconds };
    let (dealt, healed, casts) = fought(key, 0.2);
    assert!(casts >= 1.0 && dealt > 600.0, "{casts} {dealt}");
    healed / dealt
}

#[test]
fn what_lands_of_damage_over_time_as_it_is_cast_steals_life() {
    // Over a quarter of a second, most of it lands with the cast.
    let back = stolen_back(0.25);
    assert!((back - 0.2).abs() < 0.002, "{back}");
}

#[test]
fn what_is_left_of_damage_over_time_steals_life_as_it_goes_on() {
    let back = stolen_back(10.0);
    assert!((back - 0.2).abs() < 0.002, "{back}");
}

#[test]
fn what_a_key_drains_of_its_own_caster_is_damage_it_gives_back() {
    let given = |most, delivery| {
        let mut key = bolt(DamageType::Magic, 100.0, 12.0, 10_000.0);
        key.cast_time = 0.0;
        key.gives_back = Some(GivesBack { seconds: 1.0, first: 1.0, first_seconds: 1.0, share: 1.0, most, back: 1.0 });
        let amount = Formula::flat(500.0);
        let effect = PacketEffect::Damage(DamageType::True);
        key.packets.push(Packet { effect, amount, delivery, aim: Aim::Caster, crit: false });
        let (_, healed, casts) = fought(key, 0.0);
        healed / casts
    };
    let drain = Delivery::OverTime { seconds: 0.5 };
    let (whole, capped) = (given(0.0, drain), given(20.0, drain));
    assert!(whole > 300.0 && capped > 0.0 && capped < 0.5 * whole, "{whole} {capped}");
    // A price paid at the press is no damage taken.
    assert_eq!(given(0.0, Delivery::Instant), 0.0);
}
