//! The mechanics of a champion that are no single key's: each becomes one or more lasting effects.

mod again;
mod awakened;
mod counting;
mod counts;
mod death;
mod forms;
mod later;
mod marks;
mod restores;
mod spent;
mod steady;
mod takedowns;
mod trophies;
mod waiting;

pub(super) use again::{effect as again, is_a_blow};
pub(crate) use later::parts as later;
pub(crate) use later::{comes_back, sleeps_later};
pub(super) use marks::burn;
pub(super) use steady::on_hit;
pub(super) use waiting::{event, of_what_was_dealt, shortened};

use combat::Effect;
use gamedata::kit::{Kit, Mechanic};

use super::{beside, blows, changed, earned, kept, milestone, rank, swaps};
use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};

pub(super) const PASSIVE: &str = "passive";

/// Empty for a mechanic another part of the translation takes care of.
pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic) -> Vec<Effect> {
    let rank = rank::of(ctx.who, kit, mechanic);
    if rank == 0 || changed::left_behind(ctx.who, kit, mechanic) {
        return Vec::new();
    }
    use Mechanic as M;
    match mechanic {
        M::EveryNth { .. } | M::Empower { .. } => counting::every(ctx, kit, mechanic, rank),
        M::Stacking { .. } | M::AtMaxStacks { .. } | M::Building { .. } => counting::stacks(ctx, mechanic, rank),
        M::Stored { .. } | M::Mark { .. } | M::Primed { .. } => marks::effects(ctx, kit, mechanic, rank),
        M::OnCooldown { .. }
        | M::EachOnCooldown { .. }
        | M::AfterCast { .. }
        | M::Lifeline { .. }
        | M::Shrugs { .. } => waiting::effects(ctx, kit, mechanic, rank),
        M::Boomerang { .. } | M::Proxy { .. } | M::Echo { .. } | M::During { .. } | M::Reset { .. } => {
            forms::effects(ctx, kit, mechanic, rank)
        }
        M::Quiets { .. } => forms::effects(ctx, kit, mechanic, rank),
        M::Later { .. } => later::effect(ctx, kit, mechanic, rank),
        M::Restores { .. } => restores::effects(ctx, kit, mechanic, rank),
        M::Spreads { .. } | M::OnLone { .. } => beside::effects(ctx, kit, mechanic, rank),
        M::SwapsAttack { .. } => swaps::effects(ctx, mechanic, rank),
        M::KeepsMore { .. } => kept::more(ctx, mechanic, rank),
        M::Milestone { .. } => milestone::effects(ctx, mechanic),
        M::PastDeath { .. } => death::effects(ctx, mechanic, rank),
        M::Awakens { .. } => awakened::effects(ctx, kit, mechanic, rank),
        M::Trophies { share, most } => trophies::effects(ctx, *share, *most),
        M::Evolves { marks: Some(_), .. } => milestone::marks(ctx, mechanic),
        // On a key it goes into the ability itself.
        M::OnHitShare { slot, hit, .. } => {
            blows::heard(ctx, kit, *slot, hit);
            Vec::new()
        }
        M::Counter { name, .. } => {
            if !ctx.who.stacks.has(name) {
                ctx.note(|| LeftOut::new(PASSIVE, format!("how many {name} by now"), Why::UnknownCount, 0.0));
            }
            Vec::new()
        }
        // These are the keys' own, or change the stats.
        M::Recast { .. }
        | M::RapidFire { .. }
        | M::Steal { .. }
        | M::Weaken { .. }
        | M::ChosenForm { .. }
        | M::Hijack { .. }
        | M::KeepsDamage { .. }
        | M::Banks { .. }
        | M::GivesBack { .. }
        | M::QuickerBy { .. }
        | M::SpeedCap { .. }
        | M::Cleanse { .. }
        | M::Evolves { .. }
        | M::EnemyStasis { .. }
        | M::Isolates { .. }
        | M::Shatters { .. }
        | M::BlocksFirst { .. }
        | M::SpendsCharges { .. }
        | M::Ramps { .. }
        | M::CountsSooner { .. }
        | M::CostGrows { .. }
        | M::Gate { .. }
        | M::Charged { .. }
        | M::CritRule { .. }
        | M::Transform { slot: Some(_), .. } => Vec::new(),
        M::Transform { slot: None, .. } if changed::into(ctx.who, kit).is_some() => Vec::new(),
        M::NeedsForm { .. } => Vec::new(),
        M::Transform { slot: None, .. } => earned::form(ctx, kit, mechanic),
        _ => steady::effects(ctx, kit, mechanic, rank),
    }
}
