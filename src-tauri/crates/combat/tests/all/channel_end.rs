//! A channel that deals its damage in one blow: once it is over, or in part as soon as it is broken.

use combat::{
    Ability, Aim, Channeled, Control, ControlKind, DamageType, Fighter, PacketEffect, StateKind,
};

use crate::common::dummy::{caster, packet, turret, versus};

/// Long enough for nothing to trickle back in a fight of half a minute.
const ONCE: f64 = 1.0e4;

/// 1000 of true damage at the end of three seconds of channel, or at once when not `at_end`.
fn blizzard(cooldown: f64, at_end: bool) -> Fighter {
    let blow = packet(PacketEffect::Damage(DamageType::True), 1000.0, Aim::Enemy);
    let mut fighter = caster(cooldown, vec![blow]);
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter.abilities[0].channeled = Channeled {
        after: 3.0,
        stands: true,
        breaks: true,
        at_end,
        ..Channeled::default()
    };
    fighter
}

/// Someone who only takes it and uses `does` once.
fn enemy(does: Ability) -> Fighter {
    let mut fighter = turret();
    fighter.stats.base_attack_damage = 0.0;
    fighter.stats.health = 1.0e6;
    fighter.abilities = vec![does];
    fighter
}

fn stuns(after: f64) -> Ability {
    Ability {
        cooldown: ONCE,
        range: 2000.0,
        lands_after: after,
        controls: vec![Control {
            kind: ControlKind::Stun,
            seconds: 0.5,
        }],
        ..Ability::default()
    }
}

fn dealt(mine: &Fighter, does: Ability) -> f64 {
    versus(mine, &enemy(does)).mine[0].damage_dealt
}

#[test]
fn the_blow_comes_when_the_channel_is_over_and_not_as_it_begins() {
    let ward = PacketEffect::State {
        kind: StateKind::Invulnerable,
        seconds: 2.0,
    };
    let warded = Ability {
        cooldown: ONCE,
        packets: vec![packet(ward, 0.0, Aim::Caster)],
        ..Ability::default()
    };
    let (at_once, at_end) = (
        dealt(&blizzard(ONCE, false), warded.clone()),
        dealt(&blizzard(ONCE, true), warded),
    );
    // The ward goes up a step into the fight: only what lands before it gets through at once.
    assert!(at_once < 0.5 * at_end, "{at_once:.0} of {at_end:.0}");
    assert!((at_end - 1000.0).abs() < 20.0, "{at_end:.0}");
}

#[test]
fn a_broken_channel_lets_off_what_had_gone_by_and_never_more_than_the_whole() {
    let blizzard = blizzard(ONCE, true);
    let whole = dealt(&blizzard, Ability::default());
    let (early, late) = (dealt(&blizzard, stuns(1.0)), dealt(&blizzard, stuns(2.5)));
    assert!((whole - 1000.0).abs() < 20.0, "{whole:.0}");
    assert!(
        early > 0.2 * whole && early < late && late < whole,
        "{early:.0}, {late:.0} of {whole:.0}"
    );
}

#[test]
fn what_trickles_back_of_a_slow_cooldown_does_not_hold_the_blow_back() {
    let dealt = dealt(&blizzard(200.0, true), Ability::default());
    assert!(dealt > 990.0 && dealt < 1200.0, "{dealt:.0}");
}
