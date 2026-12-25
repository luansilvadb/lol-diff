//! Damage a piece puts on the attacks of the ally it helps.

use combat::{Ability, Aim, Condition, Delivery, Effect, Event};
use gamedata::gear::{Effect as Does, On, Piece};
use gamedata::kit::{Hit, HitKind, Timing};

use super::shared;
use crate::context::{ordinary, Ctx};
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::kit;
use crate::left_out::{LeftOut, Why};

/// The simulator puts damage on nobody's attacks but the owner's: the owner deals it instead, as
/// much as an ordinary ally's attacks would, and not again before those are over.
pub(super) fn effects(ctx: &Ctx, piece: &Piece, on: Event, when: &[Condition], wait: f64) -> Vec<Effect> {
    if ctx.who.alone || !matches!(piece.on, On::Ally | On::OwnerAndAlly) {
        return Vec::new();
    }
    let lent = |does: &Does| match does {
        Does::Lasting { seconds, effects } => effects.iter().find_map(|does| on_attacks(does, *seconds)),
        _ => None,
    };
    let dealt = |(hit, times, seconds): (Hit, f64, f64)| {
        let (effect, _) = kit::lands(&hit, false);
        let amount = scaled(lower(ctx, &hit.formula, 1), hit.count * times);
        let size = number(ctx, &hit.formula, 1) * hit.count * times;
        let what = "damage on an ally's attacks, dealt by the owner";
        ctx.note(|| LeftOut::new(&piece.name, what, Why::Guessed, size));
        let delivery = if seconds > 0.0 { Delivery::OverTime { seconds } } else { Delivery::Instant };
        let packets = vec![combat::Packet { delivery, ..kit::packet(effect, amount, Aim::Enemy) }];
        let shared = shared::rule(ctx, std::iter::once(piece));
        let cooldown = wait.max(seconds);
        let does = Box::new(Ability { cooldown, range: guess::FAR, packets, shared, ..Default::default() });
        Effect::Triggered { on, when: when.to_vec(), does }
    };
    piece.effects.iter().filter_map(lent).map(dealt).collect()
}

/// The hit, the attacks it comes with, and how long those take.
fn on_attacks(does: &Does, seconds: f64) -> Option<(Hit, f64, f64)> {
    let Does::Hit(hit) = does else { return None };
    if !matches!(hit.kind, HitKind::Physical | HitKind::Magic | HitKind::True) {
        return None;
    }
    match hit.timing {
        Timing::NextAttack => Some((hit.clone(), 1.0, 0.0)),
        Timing::PerAttack => Some((hit.clone(), ordinary().attack_speed * seconds, seconds)),
        _ => None,
    }
}
