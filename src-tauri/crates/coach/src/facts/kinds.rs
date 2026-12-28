//! Which kind of damage each part of a kit deals. The simulator tells who dealt it and with what,
//! but not of which kind: that is read off the part itself. One that deals several kinds is split
//! evenly between them, which is rough, and seldom needed.

use combat::{Ability, DamageType, Effect, Fighter, Packet, PacketEffect, Rule, Source, Strike};

const PHYSICAL: [f64; 3] = [1.0, 0.0, 0.0];

fn place(kind: DamageType) -> usize {
    match kind {
        DamageType::Physical => 0,
        DamageType::Magic => 1,
        DamageType::True => 2,
    }
}

fn even(kinds: impl Iterator<Item = DamageType>) -> [f64; 3] {
    let mut there = [0.0; 3];
    kinds.for_each(|kind| there[place(kind)] = 1.0);
    let count: f64 = there.iter().sum();
    if count > 0.0 {
        there.map(|share| share / count)
    } else {
        PHYSICAL
    }
}

fn of_packets(packets: &[Packet]) -> impl Iterator<Item = DamageType> + '_ {
    packets.iter().filter_map(|packet| match packet.effect {
        PacketEffect::Damage(kind) => Some(kind),
        _ => None,
    })
}

fn of_ability(ability: &Ability) -> [f64; 3] {
    let again = ability.recast.iter().flat_map(|r| of_packets(&r.packets));
    even(of_packets(&ability.packets).chain(again))
}

fn of_strikes(lists: &[&[Strike]]) -> [f64; 3] {
    even(lists.iter().flat_map(|list| list.iter()).map(|s| s.kind))
}

fn of_effect(effect: &Effect) -> [f64; 3] {
    match effect {
        Effect::OnHit(combat::Strike { kind, .. }) | Effect::Reflect { kind, .. } => {
            even([*kind].into_iter())
        }
        Effect::AfterCast { hits, .. }
        | Effect::OnCooldown { hits, .. }
        | Effect::Mark { hits, .. }
        | Effect::Burn { hits, .. }
        | Effect::WhileReady { hits, .. }
        | Effect::AttackIs { hits }
        | Effect::SecondAttack(combat::SecondAttack { hits, .. })
        | Effect::Armed { hits, .. }
        | Effect::Proxy { hits, .. }
        | Effect::NthBeside(combat::NthBeside { hits, .. })
        | Effect::Echo { hits, .. } => of_strikes(&[hits]),
        Effect::Magazine { last, .. } => of_strikes(&[last]),
        Effect::EveryNth {
            hits, per_stack, ..
        } => of_strikes(&[hits, per_stack]),
        Effect::Stored {
            while_held,
            first,
            each,
            ..
        } => of_strikes(&[while_held, first, each]),
        Effect::Triggered { does, .. } => of_ability(does),
        Effect::Rule(Rule::PastDeath { hits, .. }) => of_strikes(&[hits]),
        _ => PHYSICAL,
    }
}

pub(super) fn kinds(fighter: &Fighter, source: Source) -> [f64; 3] {
    match source {
        Source::Attack => {
            let mut effects = fighter.effects.iter();
            let other = effects.find(|effect| matches!(effect, Effect::AttackIs { .. }));
            other.map_or(PHYSICAL, of_effect)
        }
        Source::Ability(at) => fighter.abilities.get(at).map_or(PHYSICAL, of_ability),
        Source::Effect(at) => fighter.effects.get(at).map_or(PHYSICAL, of_effect),
        _ => PHYSICAL,
    }
}
