//! Turns everything a team deals into one type of damage, so that one resistance answers all of
//! it. Every effect is kept: dropping the ones that deal damage would test a much poorer enemy.

use combat::{
    Ability, Aim, DamageType, Effect, Fighter, Formula, PacketEffect, Rule, Scope, Stat, Strike,
};

pub fn only(team: &mut [Fighter], wanted: DamageType) {
    for fighter in team {
        fighter.abilities.iter_mut().for_each(|a| turn(a, wanted));
        fighter.effects.iter_mut().for_each(|e| rewrite(e, wanted));
        let attacks_replaced = fighter
            .effects
            .iter()
            .any(|e| matches!(e, Effect::AttackIs { .. }));
        // Basic attacks are physical as they come.
        if wanted != DamageType::Physical && !attacks_replaced {
            let attack = Formula::default().plus(Stat::AttackDamage, Scope::Total, 1.0);
            fighter.effects.push(Effect::AttackIs {
                hits: vec![Strike::new(wanted, attack)],
            });
        }
    }
}

fn turn(ability: &mut Ability, wanted: DamageType) {
    let further = ability.recast.iter_mut().flat_map(|r| &mut r.packets);
    for packet in ability.packets.iter_mut().chain(further) {
        if let PacketEffect::Damage(kind) = &mut packet.effect {
            // A price paid in health by the caster's side is not damage on me.
            if !matches!(packet.aim, Aim::Caster | Aim::Ally(_)) {
                *kind = wanted;
            }
        }
    }
}

fn rewrite(effect: &mut Effect, wanted: DamageType) {
    let all = |hits: &mut Vec<Strike>| hits.iter_mut().for_each(|h| h.kind = wanted);
    match effect {
        Effect::OnHit(Strike { kind, .. }) | Effect::Reflect { kind, .. } => *kind = wanted,
        Effect::AfterCast { hits, .. }
        | Effect::OnCooldown { hits, .. }
        | Effect::Mark { hits, .. }
        | Effect::Burn { hits, .. }
        | Effect::WhileReady { hits, .. }
        | Effect::AttackIs { hits }
        | Effect::SecondAttack(combat::SecondAttack { hits, .. })
        | Effect::Armed { hits, .. }
        | Effect::Proxy { hits, .. }
        | Effect::Echo { hits, .. }
        | Effect::NthBeside(combat::NthBeside { hits, .. }) => all(hits),
        Effect::Magazine { last, .. } => all(last),
        Effect::EveryNth {
            hits, per_stack, ..
        } => {
            all(hits);
            all(per_stack);
        }
        Effect::Stored {
            while_held,
            first,
            each,
            ..
        } => {
            all(while_held);
            all(first);
            all(each);
        }
        Effect::Rule(Rule::PastDeath { hits, .. }) => all(hits),
        Effect::Triggered { does, .. } => turn(does, wanted),
        Effect::Stacking { .. }
        | Effect::Stacks(_)
        | Effect::Reset { .. }
        | Effect::Amplify { .. }
        | Effect::Execute { .. }
        | Effect::Shred { .. }
        | Effect::Reduce { .. }
        | Effect::Lifeline { .. }
        | Effect::Barrier { .. }
        | Effect::SpellShield { .. }
        | Effect::Stasis { .. }
        | Effect::Undying { .. }
        | Effect::AntiHeal { .. }
        | Effect::SlowOnHit { .. }
        | Effect::Speed { .. }
        | Effect::Revive { .. }
        | Effect::Aura { .. }
        | Effect::Rule(_) => {}
    }
}
