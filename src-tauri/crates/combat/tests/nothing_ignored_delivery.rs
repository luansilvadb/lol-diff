//! Every effect a packet can have changes some fight, on every aim it means something on and by
//! every delivery.

mod common;

use combat::{
    Aim, AllyPick, BoostStat, Condition, DamageType, Delivery, Effect, Packet, PacketEffect,
    Resist, Rule, StateKind, Tag,
};
use common::coverage::{all_matter, duel, in_cast, kite, pairs, Case, Proof};
use common::dummy::packet;

/// A team of two with wounds to heal, in a fight still to be decided: what changes nobody's end
/// costs nothing.
fn hurt_team() -> Case {
    let mut case = pairs();
    case.1
        .iter_mut()
        .for_each(|foe| foe.current_health = Some(900.0));
    case.0[0].abilities.truncate(1);
    case.0[0].abilities[0].mana_cost = 0.0;
    case.0[0].current_health = Some(1200.0);
    case.0[1].current_health = Some(700.0);
    case
}

/// A setting where an effect can show: the fight, the amount and whom it is aimed at.
struct Setting {
    effect: PacketEffect,
    amount: f64,
    aim: Aim,
    case: Case,
}

fn set(effect: PacketEffect, amount: f64, aim: Aim, case: Case) -> Setting {
    Setting {
        effect,
        amount,
        aim,
        case,
    }
}

fn settings() -> Vec<(String, Setting)> {
    let shield = PacketEffect::Shield {
        seconds: 4.0,
        magic_only: false,
    };
    let boost = PacketEffect::Boost {
        stat: BoostStat::Damage,
        seconds: 6.0,
    };
    let cut = PacketEffect::Reduction {
        stat: Resist::Armor,
        seconds: 6.0,
    };
    let state = PacketEffect::State {
        kind: StateKind::Invulnerable,
        seconds: 1.5,
    };
    let strip = PacketEffect::Strip {
        stat: Resist::Armor,
        seconds: 6.0,
    };
    let cleanse = PacketEffect::Cleanse { airborne: false };
    let refund = PacketEffect::Refund {
        abilities: 0b10,
        share: false,
    };
    // A foe that shields itself, to have shields to weaken: small enough to be used up, or what
    // is taken off it would only have expired.
    let mut shielding = hurt_team();
    shielding.1[0].abilities[0]
        .packets
        .push(packet(shield, 90.0, Aim::Caster));
    // A second ability of mine to give cooldown back to.
    let mut two = pairs();
    two.0[0]
        .abilities
        .iter_mut()
        .for_each(|a| a.mana_cost = 0.0);
    let mut deferring = hurt_team();
    deferring.0[0].effects.push(Effect::Rule(Rule::Defer {
        share: 0.6,
        seconds: 5.0,
    }));
    // Someone who does more to the poisoned.
    let mut exploiting = hurt_team();
    exploiting.0[1].effects.push(Effect::Amplify {
        share: 0.6,
        when: Condition::Tagged { tag: Tag::Poisoned },
    });
    // My short arm after someone who gets away.
    let mut chase = kite();
    chase.0[0].stats.attack_range = 125.0;
    chase.1[0].stats.attack_range = 600.0;
    let team = hurt_team;
    let me = Aim::Caster;
    variants!(PacketEffect:
        Damage => set(PacketEffect::Damage(DamageType::True), 200.0, Aim::Enemy, team()),
        Heal => set(PacketEffect::Heal, 250.0, me, team()),
        Shield => set(shield, 250.0, me, team()),
        Boost => set(boost, 0.4, me, team()),
        Reduction => set(cut, 0.4, Aim::Enemy, team()),
        State => set(state, 0.0, me, team()),
        Cleanse => set(cleanse, 0.0, me, team()),
        Wound => set(PacketEffect::Wound { seconds: 8.0 }, 0.0, Aim::Enemy, team()),
        Strip => set(strip, 40.0, Aim::Enemy, team()),
        ShieldBreak => set(PacketEffect::ShieldBreak { seconds: 6.0 }, 0.6, Aim::Enemy, shielding.clone()),
        Mana => set(PacketEffect::Mana, 100.0, me, duel()),
        Refund => set(refund, 3.0, me, two),
        Crit => set(PacketEffect::Crit { true_bonus: 0.3 }, 1.0, Aim::Enemy, team()),
        Retreat => set(PacketEffect::Retreat, 500.0, me, kite()),
        Tag => set(PacketEffect::Tag { tag: Tag::Poisoned, seconds: 6.0 }, 0.0, Aim::Enemy, exploiting),
        Guard => set(PacketEffect::Guard { hits: 3.0, seconds: 6.0, at_most: 1.0 }, 60.0, me, team()),
        Pull => set(PacketEffect::Pull, 500.0, Aim::Enemy, chase),
        Push => set(PacketEffect::Push, 500.0, Aim::Enemy, kite()),
        Isolate => set(PacketEffect::Isolate { seconds: 5.0 }, 0.0, Aim::Enemy, team()),
        Shatter => set(PacketEffect::Shatter { share: 1.0 }, 0.0, Aim::Enemy, shielding),
        ClearDeferred => set(PacketEffect::ClearDeferred, 0.0, me, deferring),
    )
}

#[test]
fn every_effect_matters_where_it_means_something() {
    let proofs: Vec<Proof> = settings()
        .into_iter()
        .map(|(name, s)| in_cast(&name, &s.case, packet(s.effect, s.amount, s.aim)))
        .collect();
    all_matter(&proofs);
}

#[test]
fn the_common_effects_matter_on_every_aim() {
    let mut base = hurt_team();
    // An ally with something to lose to a cut.
    (base.0[1].stats.armor, base.0[1].stats.magic_resist) = (60.0, 40.0);
    let aims = [
        ("enemy", Aim::Enemy),
        ("caster", Aim::Caster),
        ("strongest ally", Aim::Ally(AllyPick::Strongest)),
        ("weakest ally", Aim::Ally(AllyPick::Weakest)),
        ("neediest ally", Aim::Ally(AllyPick::Neediest)),
        ("every ally", Aim::Ally(AllyPick::All)),
        ("ally in danger", Aim::Ally(AllyPick::StrongestInDanger)),
        ("neediest of all", Aim::Ally(AllyPick::NeediestOrCaster)),
        ("strongest or me", Aim::Ally(AllyPick::StrongestOrCaster)),
        (
            "in danger or me",
            Aim::Ally(AllyPick::StrongestInDangerOrCaster),
        ),
        ("the others", Aim::Ally(AllyPick::Others)),
        ("around", Aim::Around { radius: 800.0 }),
        ("splash", Aim::Splash { targets: 2.0 }),
    ];
    let mut proofs = Vec::new();
    // Damage, heal, shield, boost, reduction and state.
    for (name, s) in settings().into_iter().take(6) {
        for (aimed, aim) in aims {
            let name = format!("{name} on {aimed}");
            proofs.push(in_cast(&name, &base, packet(s.effect, s.amount, aim)));
        }
    }
    all_matter(&proofs);
}

#[test]
fn every_delivery_matters_for_the_common_effects() {
    let mut proofs = Vec::new();
    for (name, s) in settings().into_iter().take(6) {
        let deliveries = variants!(Delivery:
            Instant => Delivery::Instant,
            OverTime => Delivery::OverTime { seconds: 30.0 },
            NextAttacks => Delivery::NextAttacks { attacks: 3.0 },
            OnAttacks => Delivery::OnAttacks { seconds: 5.0 },
        );
        for (how, delivery) in deliveries.into_iter().skip(1) {
            let sent = Packet {
                delivery,
                ..packet(s.effect, s.amount, s.aim)
            };
            // Against the same packet delivered at once.
            let (_, _, at_once) = in_cast(&name, &s.case, packet(s.effect, s.amount, s.aim));
            let (_, _, later) = in_cast(&name, &s.case, sent);
            proofs.push((format!("{name} {how}"), at_once, later));
        }
    }
    all_matter(&proofs);
}
