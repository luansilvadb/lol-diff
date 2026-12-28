//! Whatever lands the blows, a cooldown each enemy keeps spends on each no more than the attention
//! it has there, or a whole one of an area over it: not one for every blow or shot.

use combat::{Channel, Counted, Effect, Fighter, Rule, Shape};

use super::common::dummy::{all_of, dummy, instant_bolt, near, turret, with};
use super::per_target::{set_off, with_unit};

/// Shots a second, seconds and share of on-hit effects of the two that channel at one target.
const AKSHAN: (f64, f64, f64) = (5.0, 1.0, 0.3);
const URGOT: (f64, f64, f64) = (3.0, 4.0, 0.5);

/// What the effect that `on` sets off adds in a whole fight against `enemies`, on a cooldown of
/// each of them or on the holder's.
fn added(mine: &Fighter, on: Counted, (seconds, per_target): (f64, bool), enemies: usize) -> f64 {
    let theirs = vec![dummy(); enemies];
    let dealt = |mine: Fighter| all_of(&[mine], &theirs).mine[0].damage_dealt;
    dealt(set_off(mine.clone(), on, seconds, per_target)) - dealt(mine.clone())
}

/// The same on a cooldown of each, long enough to go off only once on whom it waits for.
fn once(mine: &Fighter, on: Counted, enemies: usize) -> f64 {
    added(mine, on, (1000.0, true), enemies)
}

/// It never attacks: one ability that reaches anyone applies on-hit effects `on_hit` times.
fn caster(on_hit: f64) -> Fighter {
    let mut mine = turret();
    mine.stats.attack_speed = 0.0;
    let mut bolt = instant_bolt(0.0, 5.0);
    (bolt.range, bolt.on_hit) = (5000.0, on_hit);
    mine.abilities = vec![bolt];
    mine
}

fn channeling((per_second, seconds, share): (f64, f64, f64), on_hit: f64) -> Fighter {
    let mut mine = caster(on_hit);
    let channel = Channel {
        seconds,
        per_second,
        on_hit: share,
        replaces_attacks: false,
    };
    mine.abilities[0].channel = Some(channel);
    mine
}

/// An ability that only lands later.
fn late(mut mine: Fighter) -> Fighter {
    mine.abilities[0].lands_after = 0.5;
    mine
}

fn everyone(mut mine: Fighter) -> Fighter {
    mine.abilities[0].shape = Shape::Everyone;
    mine
}

/// One cast in the whole fight: no later one, over a longer step, to make up for the first.
fn cast_once(mut mine: Fighter) -> Fighter {
    mine.abilities[0].cooldown = 1000.0;
    mine
}

#[test]
fn a_channel_at_one_target_gets_it_off_once_however_many_shots_it_fires() {
    for channel in [AKSHAN, URGOT] {
        let mine = channeling(channel, 0.0);
        near(once(&mine, Counted::ATTACKS, 3), 100.0, 0.1);
    }
}

#[test]
fn a_channel_over_all_of_them_gets_it_off_on_each() {
    // So slow that no one step holds a whole shot.
    let mine = cast_once(everyone(channeling((0.5, 4.0, 0.5), 0.0)));
    near(once(&mine, Counted::ATTACKS, 3), 300.0, 0.1);
}

#[test]
fn what_counts_the_channeled_ability_gets_it_off_once_too() {
    for channel in [AKSHAN, URGOT] {
        let mine = channeling(channel, 0.0);
        near(once(&mine, Counted::ability(0), 3), 100.0, 0.1);
    }
}

#[test]
fn a_channel_that_applies_none_leaves_those_of_its_ability_at_one_target() {
    let mine = channeling((3.0, 4.0, 0.0), 3.0);
    near(once(&mine, Counted::ATTACKS, 3), 100.0, 0.1);
}

#[test]
fn an_area_that_lands_later_gets_it_off_on_each_by_its_on_hit_effects() {
    let mine = cast_once(everyone(late(caster(1.0))));
    near(once(&mine, Counted::ATTACKS, 3), 300.0, 0.1);
}

#[test]
fn no_source_of_on_hit_effects_at_one_target_gets_further_against_three_than_against_one() {
    let mut instead = channeling(AKSHAN, 0.0);
    instead.stats.attack_speed = 1.0;
    if let Some(channel) = instead.abilities[0].channel.as_mut() {
        channel.replaces_attacks = true;
    }
    let mut no_attacks = turret();
    no_attacks.stats.attack_speed = 0.0;
    let sources = [
        ("attacks", turret()),
        (
            "attacks that apply them again",
            with(turret(), Effect::Rule(Rule::OnHitAgain { share: 0.5 })),
        ),
        ("units", with_unit(no_attacks, false)),
        ("units beside attacks", with_unit(turret(), false)),
        ("an ability", caster(1.0)),
        ("an ability thrice", caster(3.0)),
        ("an ability that lands later", late(caster(1.0))),
        ("a short channel", channeling(AKSHAN, 0.0)),
        ("a long channel", channeling(URGOT, 0.0)),
        (
            "a channel that applies none",
            channeling((3.0, 4.0, 0.0), 3.0),
        ),
        ("a channel and its ability", channeling(AKSHAN, 1.0)),
        ("a channel in place of attacks", instead),
    ];
    for (name, mine) in &sources {
        for on in [Counted::ATTACKS, Counted::ANY] {
            let (one, three) = (once(mine, on, 1), once(mine, on, 3));
            let both = (one - 100.0).abs() <= 0.1 && (three - 100.0).abs() <= 0.1;
            assert!(
                both,
                "{name}: {one:.1} against one, {three:.1} against three"
            );
            // Time goes by faster for cooldowns with more people there, so the measure of one at
            // a time is the holder's own cooldown, against the same three.
            for seconds in [10.0, 2.0] {
                let each = added(mine, on, (seconds, true), 3);
                let holder = added(mine, on, (seconds, false), 3);
                let within = each <= 1.01 * holder;
                assert!(
                    within,
                    "{name}, {seconds} s: {each:.1}, the holder's {holder:.1}"
                );
            }
        }
    }
}
