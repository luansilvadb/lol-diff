//! Every event sets a triggered effect off somewhere, and every part of what it does counts.

mod common;

use combat::{
    Ability, Against, Aim, Condition, Control, ControlKind, Counted, DamageType, Effect, Event,
    Fighter, Hitters, PacketEffect,
};
use common::coverage::{all_matter, duel, mine, pairs, Case, Proof};
use common::dummy::{instant_bolt, packet};

fn proc_on(on: Event, when: Vec<Condition>) -> Effect {
    Effect::Triggered {
        on,
        when,
        does: Box::new(instant_bolt(150.0, 2.0)),
    }
}

fn given(name: &str, base: &Case, effect: Effect) -> Proof {
    mine(name, base, |f| f.effects.push(effect.clone()))
}

/// The duel after `ready` has changed my fighter.
fn prepared(ready: impl Fn(&mut Fighter)) -> Case {
    let mut case = duel();
    ready(&mut case.0[0]);
    case
}

/// Keeper's heal and shield sent to the ally, so that there is someone to support.
fn supporting() -> Case {
    let mut case = pairs();
    let keeper: &mut Ability = &mut case.0[0].abilities[1];
    keeper.mana_cost = 0.0;
    keeper.packets[0].aim = Aim::Ally(combat::AllyPick::Weakest);
    case.0[1].current_health = Some(700.0);
    case
}

#[test]
fn every_event_sets_something_off() {
    let holding = |kind| {
        prepared(move |f| {
            f.abilities[0].controls = vec![Control { kind, seconds: 0.5 }];
        })
    };
    let slowing = prepared(|f| {
        f.effects.push(Effect::SlowOnHit {
            share: 0.3,
            seconds: 1.0,
        })
    });
    let energized = Event::Energized {
        per_attack: 20.0,
        per_second: 10.0,
    };
    let cases = variants!(Event:
        Start => (Event::Start, duel()),
        Every => (Event::Every, duel()),
        Counted => (Event::Counted(Counted::ATTACKS), duel()),
        Landed => (Event::Landed(Counted::ATTACKS), duel()),
        Cast => (Event::Cast(0b10), duel()),
        Hurt => (Event::Hurt(Against::All), duel()),
        Impair => (Event::Impair, slowing),
        Immobilize => (Event::Immobilize, holding(ControlKind::Stun)),
        Controlled => (Event::Controlled, duel()),
        Support => (Event::Support, supporting()),
        Shielded => (Event::Shielded, duel()),
        Takedown => (Event::Takedown, pairs()),
        HealthBelow => (Event::HealthBelow(0.7), duel()),
        Energized => (energized, duel()),
        HealthDealt => (Event::HealthDealt { share: 0.1, within: 0.0 }, duel()),
        HurtBy => (Event::HurtBy { damage: 200.0, within: 0.0 }, duel()),
        Nth => (third(Hitters::Holder), duel()),
    );
    let proofs: Vec<Proof> = cases
        .into_iter()
        .map(|(name, (on, base))| given(&name, &base, proc_on(on, Vec::new())))
        .collect();
    all_matter(&proofs);
}

fn third(by: Hitters) -> Event {
    Event::Nth {
        counted: Counted::ATTACKS,
        by,
        every: 3,
        within: 0.0,
        rest: 0.0,
    }
}

#[test]
fn every_part_of_what_is_counted_matters() {
    let base = pairs();
    let plain = third(Hitters::Holder);
    let part = |name: &str, on: Event| {
        let (_, _, without) = given(name, &base, proc_on(plain, Vec::new()));
        let (_, _, with) = given(name, &base, proc_on(on, Vec::new()));
        (name.to_string(), without, with)
    };
    let nth = |counted, every, within, rest| Event::Nth {
        counted,
        by: Hitters::Holder,
        every,
        within,
        rest,
    };
    let (attacks, any) = (Counted::ATTACKS, Counted::ANY);
    all_matter(&[
        part("counted", nth(any, 3, 0.0, 0.0)),
        part("by the team", third(Hitters::Team)),
        part("every", nth(attacks, 5, 0.0, 0.0)),
        part("within", nth(attacks, 3, 1.5, 0.0)),
        part("rest", nth(attacks, 3, 0.0, 8.0)),
    ]);
    // The ally of the pairs shoots; one at arm's length counts.
    let mut close = pairs();
    close.0[1].stats.attack_range = 150.0;
    let (_, _, alone) = given("melee", &close, proc_on(plain, Vec::new()));
    let (_, _, helped) = given(
        "melee",
        &close,
        proc_on(third(Hitters::MeleeTeam), Vec::new()),
    );
    all_matter(&[("by the melee".to_string(), alone, helped)]);
}

#[test]
fn every_kind_of_damage_taken_can_set_something_off() {
    // The foe's bolt is magic and its attacks physical.
    let proofs: Vec<Proof> = [Against::Attacks, Against::Magic, Against::Physical]
        .into_iter()
        .map(|of| {
            let name = format!("hurt by {of:?}");
            given(&name, &duel(), proc_on(Event::Hurt(of), Vec::new()))
        })
        .collect();
    all_matter(&proofs);
}

#[test]
fn every_part_of_a_triggered_ability_matters() {
    let base = duel();
    let with = |name: &str, change: fn(&mut Ability)| {
        let plain = instant_bolt(150.0, 4.0);
        let mut other = plain.clone();
        change(&mut other);
        let proc_of = |does| Effect::Triggered {
            on: Event::Every,
            when: Vec::new(),
            does: Box::new(does),
        };
        let (_, _, without) = given(name, &base, proc_of(plain));
        let (_, _, with) = given(name, &base, proc_of(other));
        (name.to_string(), without, with)
    };
    all_matter(&[
        with("cooldown", |a| a.cooldown = 1.0),
        with("charges", |a| a.charges = 3),
        with("mana cost", |a| a.mana_cost = 120.0),
        with("cast time", |a| a.cast_time = 1.5),
        with("range", |a| a.range = 10.0),
        with("shape and packets", |a| {
            a.packets = vec![packet(
                PacketEffect::Damage(DamageType::True),
                400.0,
                Aim::Enemy,
            )];
        }),
        with("controls", |a| {
            a.controls = vec![Control {
                kind: ControlKind::Stun,
                seconds: 1.0,
            }];
        }),
        with("attack reset", |a| a.resets_attack = true),
    ]);
}
