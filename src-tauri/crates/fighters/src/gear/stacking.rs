//! What a rune or item builds up hit by hit during a fight.

use combat::{Bonus, Effect, Stacks};
use gamedata::gear::{DamageFilter, Effect as Does, Piece, Stacking, Trigger};

use super::{amplify, shared};
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

/// All the pieces of one name fill the same stacks, whatever adds them.
pub(super) fn effects(ctx: &Ctx, pieces: &[&Piece]) -> Vec<Effect> {
    let mut out = Vec::new();
    let mut found: Option<&Stacking> = None;
    let mut gains = Stacks::default();
    for piece in pieces {
        for stacking in piece.effects.iter().filter_map(stacking) {
            if let Some(shred) = shred(ctx, piece, stacking) {
                out.push(shred);
                continue;
            }
            let each = f64::from(stacking.per_trigger);
            match piece.trigger {
                Trigger::Attack => gains.per_attack += each,
                Trigger::NthAttack { every } => gains.per_attack += each / f64::from(every.max(1)),
                Trigger::Hit | Trigger::Damage => {
                    gains.per_attack += each;
                    gains.per_hit += each;
                }
                Trigger::AbilityHit => gains.per_hit += each,
                Trigger::Cast => gains.per_cast += each,
                Trigger::MagicDamageTaken | Trigger::PhysicalDamageTaken | Trigger::DamageTaken => {
                    gains.per_second += each * guess::HURT_STACKS_PER_SECOND;
                }
                _ => {}
            }
            // One of them may be there only to add stacks.
            if found.is_none() || !(stacking.per_stack.is_empty() && stacking.at_max.is_empty()) {
                found = Some(stacking);
            }
        }
    }
    let Some(stacking) = found else { return out };
    let max = f64::from(stacking.max.max(1));
    let name = pieces.first().map_or("", |piece| &piece.name);
    let given = |all: &[Does]| {
        let mut bonus = Bonus::default();
        all.iter().for_each(|does| add(ctx, name, does, &mut bonus));
        bonus
    };
    out.push(Effect::Stacks(Stacks {
        max,
        seconds: stacking.seconds.unwrap_or(0.0),
        each: given(&stacking.per_stack),
        at_max: given(&stacking.at_max),
        ..gains
    }));
    out
}

pub(super) fn stacking(does: &Does) -> Option<&Stacking> {
    match does {
        Does::Stacking(stacking) => Some(stacking),
        _ => None,
    }
}

/// Resistances cut a little more by each hit.
fn shred(ctx: &Ctx, piece: &Piece, stacking: &Stacking) -> Option<Effect> {
    let shred = stacking.per_stack.iter().find_map(|does| match does {
        Does::Shred(shred) if shred.percent => Some(shred),
        _ => None,
    })?;
    let share = |amount: &Option<gamedata::kit::Formula>| amount.as_ref().map_or(0.0, |amount| number(ctx, amount, 1));
    Some(Effect::Shred {
        group: shared::stacks(piece),
        armor: share(&shred.armor),
        magic_resist: share(&shred.magic_resist),
        max_stacks: f64::from(stacking.max),
    })
}

fn add(ctx: &Ctx, name: &str, does: &Does, bonus: &mut Bonus) {
    let (stat, amount) = match does {
        Does::Boost(raised) => (words::boost(raised.stat), number(ctx, &raised.amount, 1)),
        Does::Grant(grant) => {
            let physical = grant.stat == gamedata::gear::GearStat::AdaptiveForce && ctx.known().physical;
            let known = words::grant(grant.stat, physical);
            (known.map(|(stat, _)| stat), number(ctx, &grant.amount, 1) * known.map_or(1.0, |(_, unit)| unit))
        }
        Does::Amplify(more) => {
            let part = if more.of == DamageFilter::All { 1.0 } else { amplify::part(ctx, more.of) };
            (Some(combat::BoostStat::Damage), number(ctx, &more.amount, 1) * part)
        }
        _ => (None, 0.0),
    };
    let stacks = stat.is_some_and(|stat| words::stack(bonus, stat, amount));
    if !stacks {
        ctx.note(|| LeftOut::new(name, "a stack's effect", Why::NoWord, amount));
    }
}
