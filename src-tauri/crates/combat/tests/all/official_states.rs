//! States and channels as the official texts have them: what ends with a channel, what comes at its
//! end, who can reach two that are apart.

use combat::{
    AllyPick, Channel, Channeled, Control, ControlKind, Counted, Effect, Fighter,
    PacketEffect, Rule,
};

use crate::common::dummy::{all_of, caster, dummy, gunner, near, packet, turret, versus, with};

const ONCE: f64 = 60.0;

/// Holds its target for `seconds`, `lands_after` seconds into the fight, and does nothing else.
fn holder(kind: ControlKind, seconds: f64, lands_after: f64) -> Fighter {
    let mut fighter = caster(ONCE, Vec::new());
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter.abilities[0].controls = vec![Control { kind, seconds }];
    fighter.abilities[0].lands_after = lands_after;
    fighter
}

#[test]
fn a_suppression_ends_with_the_channel_that_keeps_it_up() {
    let grip = |tethers: bool| {
        let mut grip = holder(ControlKind::Airborne, 8.0, 0.0);
        grip.abilities[0].channeled = Channeled {
            after: 8.0,
            breaks: true,
            tethers,
            ..Channeled::default()
        };
        grip
    };
    // Whoever it holds attacks by 100 a second, and breaks the channel halfway through.
    let mut held = turret();
    held.stats.health = 1.0e6;
    held.abilities = holder(ControlKind::Stun, 8.0, 2.0).abilities;
    let answered = |tethers: bool| versus(&grip(tethers), &held).theirs[0].damage_dealt;
    let (kept, freed) = (answered(false), answered(true));
    near(kept, 2200.0, 30.0);
    assert!(freed > kept + 80.0, "{kept} then {freed}");
}

#[test]
fn stopping_a_channel_leaves_what_other_casts_had_pending() {
    let attacks = |silenced: bool| {
        let mut fighter = turret();
        fighter.stats.health = 1.0e6;
        // Four seconds of casting that nothing stops, beside a channel that a silence does.
        let cast = |cast_time: f64| combat::Ability {
            cooldown: ONCE,
            range: 1000.0,
            cast_time,
            ..combat::Ability::default()
        };
        let mut channel = cast(0.0);
        channel.channeled.breaks = true;
        channel.channel = Some(Channel {
            seconds: 4.0,
            per_second: 1.0,
            on_hit: 0.0,
            replaces_attacks: false,
        });
        fighter.abilities = vec![cast(4.0), channel];
        let kind = if silenced {
            ControlKind::Silence
        } else {
            ControlKind::Root
        };
        versus(&fighter, &holder(kind, 0.5, 1.0)).mine[0].attacks
    };
    near(attacks(true), attacks(false), 0.3);
}

#[test]
fn whoever_is_apart_gets_no_shield_from_the_others() {
    let prevented = |seconds: f64| {
        let alone = PacketEffect::Isolate { seconds };
        let mut jailer = caster(ONCE, vec![packet(alone, 0.0, combat::Aim::Enemy)]);
        jailer.stats.health = 1.0e6;
        let ward = PacketEffect::Shield {
            seconds: 5.0,
            magic_only: false,
        };
        let neediest = combat::Aim::Ally(AllyPick::Neediest);
        let mut medic = caster(1.0, vec![packet(ward, 50.0, neediest)]);
        medic.stats.base_attack_damage = 0.0;
        medic.stats.health = 1.0e6;
        let mine = [jailer, medic];
        all_of(&mine, &[turret()]).mine[1].damage_prevented
    };
    assert!(prevented(0.0) > 200.0, "{}", prevented(0.0));
    near(prevented(ONCE), 0.0, 20.0);
}

#[test]
fn two_counts_of_one_key_are_one_use_counted_the_larger_way() {
    let done = |counts: &[f64]| {
        let third = Effect::EveryNth {
            counted: Counted::ability(0),
            every: 3,
            per_target: false,
            hits: crate::common::dummy::flat(100.0),
            per_stack: Vec::new(),
            crowd: combat::Crowd::default(),
        };
        let fighter = counts.iter().fold(with(gunner(5.0), third), |fighter, &times| {
            with(fighter, Effect::Rule(Rule::CountsTimes { ability: 0, times }))
        });
        versus(&fighter, &dummy()).mine[0].damage_dealt
    };
    near(done(&[2.0, 3.0]), done(&[3.0]), 1.0e-6);
    assert!(done(&[3.0]) > done(&[2.0]) + 100.0);
}
