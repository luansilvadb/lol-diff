//! What goes on for a while: the life that damage over time steals, as it is cast and later, and the
//! health a key takes of its own caster by the second, which what it gives back counts.

use combat::{
    simulate_explained, Ability, Aim, DamageType, Delivery, Fighter, Formula, GivesBack, Packet, PacketEffect, Scene,
    Source,
};

use super::common::dummy::{all_of, dummy, instant_bolt, near, stretch, turret};
use super::common::{body, bolt};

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
    // The cap is for the damage taken: what the key drains of its caster comes back beside it.
    assert!(whole > 300.0 && (capped - whole).abs() < 1.0, "{whole} {capped}");
    // A price paid at the press is no damage taken.
    assert_eq!(given(0.0, Delivery::Instant), 0.0);
}

/// Health got back in front of `foe` by a body whose first key keeps `most` of the damage taken at
/// most and drains `drained` of its caster over half a second, with `others` pressed beside it.
fn given_back(most: f64, drained: f64, foe: Fighter, others: &[Ability]) -> f64 {
    let mut key = bolt(DamageType::Magic, 100.0, 12.0, 10_000.0);
    key.cast_time = 0.0;
    key.gives_back = Some(GivesBack { seconds: 1.0, first: 1.0, first_seconds: 1.0, share: 1.0, most, back: 1.0 });
    key.packets.push(price(drained, Delivery::OverTime { seconds: 0.5 }));
    let mut mine = body(20_000.0);
    mine.abilities = [std::slice::from_ref(&key), others].concat();
    let (_, parts) = match simulate_explained(Scene::TeamFight, &[mine], &[foe]) {
        Ok(found) => found,
        Err(error) => panic!("{error}"),
    };
    let own = parts.iter().filter(|part| part.mine && part.fighter == 0 && part.source == Source::Sustain);
    own.map(|part| part.aid).sum()
}

fn price(health: f64, delivery: Delivery) -> Packet {
    let effect = PacketEffect::Damage(DamageType::True);
    Packet { effect, amount: Formula::flat(health), delivery, aim: Aim::Caster, crit: false }
}

#[test]
fn only_what_its_own_key_drains_comes_back_on_top_of_the_cap() {
    let alone = given_back(20.0, 500.0, dummy(), &[]);
    assert!(alone > 300.0, "{alone}");
    near(given_back(20.0, 1000.0, dummy(), &[]), 2.0 * alone, 1.0);
    // Another key pays 300 at the press, in the same second: that is not this one's to give back.
    let mut other = bolt(DamageType::Magic, 100.0, 12.0, 10_000.0);
    other.cast_time = 0.0;
    other.packets.push(price(300.0, Delivery::Instant));
    near(given_back(20.0, 500.0, dummy(), &[other]), alone, 1.0);
    // Hit by 100 a second, it keeps of that up to its cap, and the price comes back beside it.
    let (hurt, taken) = (given_back(20.0, 500.0, turret(), &[]), given_back(20.0, 0.0, turret(), &[]));
    assert!(taken > 0.0 && taken < given_back(0.0, 0.0, turret(), &[]), "{taken}");
    near(hurt, taken + alone, 1.0);
}

/// Health given back by the one use of a key whose window of `seconds` keeps all of the damage in its
/// first `first_seconds` and `share` of it after, with `mates` on its side and itself among them and
/// `foes` enemies. All that hurts is one enemy's 400 a second.
fn kept_by((mates, foes): (usize, usize), seconds: f64, first_seconds: f64, share: f64) -> f64 {
    let mut mine = body(1.0e5);
    mine.current_health = Some(5.0e4);
    let mut key = instant_bolt(1.0, 1000.0);
    key.gives_back = Some(GivesBack { seconds, first: 1.0, first_seconds, share, most: 0.0, back: 1.0 });
    mine.abilities = vec![key];
    let mut foe = turret();
    foe.stats.base_attack_damage = 400.0;
    foe.stats.health = 1.0e6;
    let mut theirs = vec![foe];
    theirs.resize(foes, dummy());
    let mut ours = vec![mine];
    ours.resize(mates, dummy());
    all_of(&ours, &theirs).mine[0].damage_prevented
}

fn kept_in_window(foes: usize, first_seconds: f64, share: f64) -> f64 {
    kept_by((1, foes), 6.0, first_seconds, share)
}

/// Like a reduction of damage, what keeps a share of it runs out by the clock: in a large fight the
/// time it covers is as much shorter as the cooldown that brings it back.
#[test]
fn the_window_that_keeps_damage_runs_out_by_the_clock() {
    near(kept_in_window(1, 0.0, 1.0), 2400.0, 100.0);
    near(kept_in_window(5, 0.0, 1.0), 2400.0 / stretch(6.0), 100.0);
}

#[test]
fn the_first_part_of_that_window_runs_out_by_the_same_clock() {
    // 1.5 s of all of it and 4.5 s of a quarter.
    near(kept_in_window(1, 1.5, 0.25), 1050.0, 100.0);
    near(kept_in_window(5, 1.5, 0.25), 1050.0 / stretch(6.0), 60.0);
}

/// Dr. Mundo's own seconds, 3 of them and 0.75: in a large fight what a slice of a use leaves of the
/// window is shorter than a step.
#[test]
fn a_window_shorter_than_a_step_keeps_the_whole_of_its_first_part() {
    // By hand: 0.75 s of all of it and 2.25 s of a quarter, 525, over the clock of the fight.
    near(kept_by((1, 1), 3.0, 0.75, 0.25), 525.0, 20.0);
    near(kept_by((1, 5), 3.0, 0.75, 0.25), 525.0 / stretch(6.0), 10.0);
    // Five a side, the damage is shared out: of what a window of all of it keeps, 0.4375.
    let whole = kept_by((5, 5), 3.0, 3.0, 1.0);
    near(kept_by((5, 5), 3.0, 0.75, 0.25) / whole, 0.4375, 0.02);
}
