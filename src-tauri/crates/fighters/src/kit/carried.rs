//! When a bonus of the passive that ends is there: with the attacks a cast empowers, when the
//! champion comes out of hiding, and otherwise after each cast.

use combat::{Counted, Event, Hitters};
use gamedata::kit::{Ability, Boost, BoostStat, Kit, Mechanic, Slot, StateKind, Trigger};

use super::cooldown::rate;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::words;

/// Attacks each cast empowers, by what the passive says.
fn by_cast(kit: &Kit) -> Option<f64> {
    let passive = kit.abilities.iter().filter(|sheet| sheet.slot == Slot::P);
    passive.filter_map(|sheet| sheet.empowered).map(|empowered| f64::from(empowered.attacks)).next()
}

/// How long it lasts of the `given` seconds: speed for so many attacks is gone once they are made,
/// at that speed.
pub(super) fn lasts(ctx: &Ctx, sheet: &Ability, raised: &Boost, rank: u8, given: f64) -> f64 {
    let Some(empowered) = sheet.empowered.filter(|_| raised.stat == BoostStat::AttackSpeed) else { return given };
    let stats = ctx.stats();
    let faster = stats.attack_speed + stats.attack_speed_ratio * number(ctx, &raised.amount, rank);
    (f64::from(empowered.attacks) / faster.max(0.2)).min(given)
}

/// What brings it, the seconds before it can come again and in how many of the fights it does.
pub(super) fn moment(ctx: &Ctx, sheet: &Ability) -> (Event, f64, f64) {
    let hides = sheet.states.iter().any(|state| state.kind == StateKind::Invisible && state.seconds.is_some());
    if hides {
        return (Event::Start, guess::WHOLE_FIGHT, guess::OUT_OF_HIDING);
    }
    (Event::Cast(ctx.who.casts.own()), guess::STATE_SECONDS, 1.0)
}

/// What makes a passive take resistances away: every so many hits on the same enemy, where the hit
/// that comes with it is counted so, or else each attack.
pub(super) fn struck(ctx: &Ctx, kit: &Kit, slot: Slot) -> Event {
    let counted = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::EveryNth { counted, every, hits, .. } if hits.iter().any(|hit| hit.ranks_of == Some(slot)) => {
            Some((words::counted(&ctx.who.casts, counted), *every))
        }
        _ => None,
    });
    match counted {
        Some((counted, every)) => {
            Event::Nth { counted, by: Hitters::Holder, every, within: guess::MARK_SECONDS, rest: 0.0 }
        }
        None => Event::Counted(Counted::ATTACKS),
    }
}

/// Charges a second that `gained_by` brings a key. An attack that does is one a cast empowered,
/// where the passive has those.
pub(super) fn charges(ctx: &Ctx, kit: &Kit, gained_by: &[Trigger]) -> f64 {
    let all = rate(ctx, gained_by);
    match by_cast(kit).filter(|_| gained_by == [Trigger::Attack]) {
        Some(attacks) => all.min(attacks * ctx.who.casts.paces.iter().sum::<f64>()),
        None => all,
    }
}
