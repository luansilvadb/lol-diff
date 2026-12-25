//! What keeps a unit alive: shields, states and second chances. A victim of 1000 health under 100
//! damage a second falls after 10 seconds.

mod common;

use combat::{
    Aim, Control, ControlKind, DamageType, Effect, Fighter, Formula, PacketEffect, StateKind,
};
use common::body;
use common::dummy::{caster, gunner, near, packet, turret, versus, with};

fn victim() -> Fighter {
    body(1000.0)
}

fn magic_turret() -> Fighter {
    let mut fighter = turret();
    fighter.effects.push(Effect::AttackIs {
        hits: vec![combat::Strike::new(DamageType::Magic, Formula::flat(100.0))],
    });
    fighter
}

fn survives(attacker: &Fighter, victim: &Fighter) -> f64 {
    versus(attacker, victim).time_to_kill
}

/// A victim that uses `effect` on itself once.
fn using(effect: PacketEffect, amount: f64) -> Fighter {
    let mut fighter = caster(1000.0, vec![packet(effect, amount, Aim::Caster)]);
    fighter.stats.health = 1000.0;
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

#[test]
fn a_barrier_adds_to_health_and_a_magic_one_only_against_magic() {
    let barrier = |magic_only| {
        let amount = Formula::flat(500.0);
        with(victim(), Effect::Barrier { amount, magic_only })
    };
    let plain = survives(&turret(), &victim());
    near(survives(&turret(), &barrier(false)) - plain, 5.0, 0.6);
    near(survives(&turret(), &barrier(true)), plain, 0.01);
    near(survives(&magic_turret(), &barrier(true)) - plain, 5.0, 0.6);
}

#[test]
fn states_postpone_death_by_their_time() {
    let plain = survives(&turret(), &victim());
    for kind in [
        StateKind::Invulnerable,
        StateKind::Untargetable,
        StateKind::Stasis,
    ] {
        let state = PacketEffect::State { kind, seconds: 3.0 };
        let later = survives(&turret(), &using(state, 0.0)) - plain;
        assert!((2.4..=3.6).contains(&later), "{kind:?} bought {later}");
    }
    // One that falls at 5 s, while steps are still half a second: the end of a floor is told to
    // within a step, and past 8 s a step is a whole second.
    let undying = with(
        body(500.0),
        Effect::Undying {
            seconds: 2.0,
            cooldown: 0.0,
        },
    );
    near(
        survives(&turret(), &undying) - survives(&turret(), &body(500.0)),
        2.0,
        0.6,
    );
}

#[test]
fn a_spell_shield_cancels_one_ability() {
    let shielded = with(
        common::dummy::dummy(),
        Effect::SpellShield { cooldown: 0.0 },
    );
    let lost = versus(&gunner(5.0), &common::dummy::dummy()).mine[0].damage_dealt
        - versus(&gunner(5.0), &shielded).mine[0].damage_dealt;
    near(lost, 100.0, 10.0);
}

#[test]
fn control_immunity_stops_holds() {
    let mut holder = turret();
    let mut hold = common::dummy::instant_bolt(0.0, 100.0);
    hold.controls = vec![Control {
        kind: ControlKind::Stun,
        seconds: 2.0,
    }];
    holder.abilities = vec![hold];
    let immune = PacketEffect::State {
        kind: StateKind::CcImmune,
        seconds: 100.0,
    };
    let free = using(immune, 0.0);
    let held = versus(&holder, &victim()).mine[0].control_seconds;
    let resisted = versus(&holder, &free).mine[0].control_seconds;
    // Both casts start together, so the very first moment of the hold still gets through.
    assert!(held > 1.5 && resisted < 0.3 * held, "{held} {resisted}");
}

#[test]
fn a_lifeline_shield_for_magic_ignores_physical_damage() {
    let lifeline = |magic_only| {
        let effect = Effect::Lifeline {
            cooldown: 0.0,
            below: 0.3,
            shield: Formula::flat(500.0),
            heal: Formula::default(),
            seconds: 20.0,
            magic_only,
        };
        with(victim(), effect)
    };
    let plain = survives(&turret(), &victim());
    near(survives(&turret(), &lifeline(true)), plain, 0.01);
    assert!(survives(&magic_turret(), &lifeline(true)) > plain + 2.0);
}
