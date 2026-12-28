//! What an effect does by one channel, taken away from it.

use combat::{Bonus, Effect, Formula, Rule, Strike};

use super::strip::{ability, formula};
use super::Channel;

/// Effects that are nothing but the channel.
pub(super) fn is_all(one: &Effect, channel: Channel) -> bool {
    match channel {
        Channel::Area => matches!(one, Effect::NthBeside(_)),
        Channel::OnHit => matches!(
            one,
            Effect::OnHit { .. } | Effect::Rule(Rule::OnHitAgain { .. })
        ),
        Channel::SelfShield => matches!(
            one,
            Effect::Barrier { .. } | Effect::Rule(Rule::Overheal { .. })
        ),
        Channel::SelfHeal => matches!(one, Effect::Rule(Rule::AllyVamp { .. })),
        Channel::AllyBoost => matches!(one, Effect::Aura { .. }),
        Channel::Slow => matches!(one, Effect::SlowOnHit { .. }),
        Channel::Speed => matches!(one, Effect::Speed { .. }),
        Channel::Shred => matches!(one, Effect::Shred { .. }),
        Channel::Execute => matches!(one, Effect::Execute { .. }),
        Channel::Untouched => matches!(
            one,
            Effect::Revive { .. }
                | Effect::Stasis { .. }
                | Effect::Undying { .. }
                | Effect::SpellShield { .. }
                | Effect::Rule(Rule::Hatch { .. })
        ),
        _ => false,
    }
}

pub(super) fn effect(one: &mut Effect, channel: Channel) {
    match one {
        Effect::Triggered { does, .. } => ability(does, channel),
        Effect::Stacking { each, .. } => bonus(each, channel),
        Effect::SecondAttack(second) if channel == Channel::Area => second.beside = 0.0,
        Effect::Stored { at_max, .. } => bonus(at_max, channel),
        Effect::Lifeline { shield, heal, .. } => match channel {
            Channel::SelfShield => *shield = Formula::default(),
            Channel::SelfHeal => *heal = Formula::default(),
            _ => {}
        },
        _ => {}
    }
    if let Effect::AfterCast { crowd, .. }
    | Effect::EveryNth { crowd, .. }
    | Effect::Mark { crowd, .. } = one
    {
        match channel {
            Channel::Slow => crowd.slows.clear(),
            Channel::Control => crowd.controls.clear(),
            _ => {}
        }
    }
    if channel == Channel::Execute {
        strikes(one, |hit| formula(&mut hit.damage));
    }
}

/// Every hit an effect deals.
fn strikes(one: &mut Effect, mut change: impl FnMut(&mut Strike)) {
    match one {
        Effect::OnHit { damage, .. } => formula(damage),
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
        | Effect::Echo { hits, .. } => hits.iter_mut().for_each(change),
        Effect::EveryNth {
            hits, per_stack, ..
        } => hits.iter_mut().chain(per_stack).for_each(change),
        Effect::Magazine { last, .. } => last.iter_mut().for_each(change),
        Effect::Stored {
            while_held,
            first,
            each,
            ..
        } => {
            let all = while_held.iter_mut().chain(first).chain(each);
            all.for_each(&mut change);
        }
        _ => {}
    }
}

fn bonus(one: &mut Bonus, channel: Channel) {
    match channel {
        Channel::SelfHeal => (one.life_steal, one.omnivamp) = (0.0, 0.0),
        Channel::Speed => (one.move_speed, one.flat_move_speed) = (0.0, 0.0),
        Channel::Shred => {
            (one.lethality, one.armor_pen) = (0.0, 0.0);
            (one.magic_pen, one.magic_pen_flat) = (0.0, 0.0);
        }
        _ => {}
    }
}
