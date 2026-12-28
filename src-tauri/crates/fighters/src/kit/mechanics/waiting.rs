//! What goes off once and then has to wait: for a cooldown, a cast, or the last of the health.

use combat::{Ability, Effect, Event};
use gamedata::gear::Refunded;
use gamedata::kit::{Factor, Formula, Hit, HitKind, Kit, Mechanic, Slot, Stat, Trigger};

use super::{again, PASSIVE};
use crate::context::Ctx;
use crate::formula::{lower, number};
use crate::guess;
use crate::kit::{boost, control, cooldown, hits, rank, whom};
use crate::left_out::{LeftOut, Why};
use crate::words;

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    match mechanic {
        Mechanic::OnCooldown { counted, cooldown, hits: dealt, controls } => {
            let own = number(ctx, cooldown, rank);
            let waits = (shortened(ctx, kit, own), 1, on_each(kit, own, rank));
            on_cooldown(ctx, kit, counted, waits, dealt, controls, rank)
        }
        Mechanic::EachOnCooldown { count, counted, cooldown, hits: dealt } => {
            // Each comes back on its own while the others do, and they are spread around the champion:
            // one is there as often as all of them together come back, and not all of them at once.
            let each = number(ctx, cooldown, rank) / f64::from((*count).max(1));
            on_cooldown(ctx, kit, counted, (each, 1, false), dealt, &[], rank)
        }
        Mechanic::AfterCast { hits: dealt, controls, .. } => {
            let crowd = control::held(ctx, PASSIVE, controls, rank).crowd();
            let struck = hits::strikes(ctx, dealt, rank, 1.0);
            let mut out = vec![Effect::AfterCast { hits: struck, cooldown: 0.0, crowd }];
            // The blow after each cast.
            out.extend(again::from(ctx, dealt, &[Trigger::AnyCast], 1.0));
            let pace = 1.0 / ctx.who.casts.hits_per_second.max(0.1);
            let on = Event::Counted(combat::Counted::ATTACKS);
            out.extend(hits::whenever(on, pace, hits::aid(ctx, kit, None, dealt, rank)));
            out
        }
        // What gives neither health nor a shield there is something else, as a double left behind.
        Mechanic::Lifeline { below, hits: given, .. } if given.is_empty() => {
            ctx.note(|| LeftOut::new(PASSIVE, "Lifeline: what it does when low on health", Why::NoWord, *below));
            Vec::new()
        }
        Mechanic::Lifeline { below, cooldown, hits: given } => {
            vec![lifeline(ctx, *below, number(ctx, cooldown, rank), given, rank)]
        }
        // It frees the champion as soon as it is held.
        Mechanic::Shrugs { cooldown } => {
            let free = combat::PacketEffect::Cleanse { airborne: true };
            let packets = vec![boost::packet(free, combat::Formula::default(), combat::Aim::Caster)];
            hits::whenever(Event::Controlled, number(ctx, cooldown, rank), packets).into_iter().collect()
        }
        _ => Vec::new(),
    }
}

fn on_cooldown(
    ctx: &Ctx,
    kit: &Kit,
    counted: &[Trigger],
    (cooldown, charges, per_target): (f64, u8, bool),
    dealt: &[Hit],
    controls: &[gamedata::kit::Control],
    rank: u8,
) -> Vec<Effect> {
    let events = words::counted(&ctx.who.casts, counted);
    let held = control::held(ctx, PASSIVE, controls, rank);
    let simple = charges <= 1 && held.is_empty() && dealt.iter().all(|hit| words::damage(hit.kind).is_some());
    if simple && !per_target && events != combat::Counted::default() {
        return vec![Effect::OnCooldown { counted: events, cooldown, hits: hits::strikes(ctx, dealt, rank, 1.0) }];
    }
    let way = hits::Way { rank, ..Default::default() };
    let packets = hits::counting(ctx, PASSIVE, dealt, rank)
        .into_iter()
        .map(|(hit, share)| (hit.source.as_str(), hits::packet(ctx, hit, &way, share)))
        .collect();
    let packets = whom::sent(ctx, kit, None, packets);
    let mut does = Ability { cooldown, charges, packets, per_target, range: guess::FAR, ..Default::default() };
    held.join(&mut does);
    let when = Vec::new();
    vec![Effect::Triggered { on: event(ctx, counted), when, does: Box::new(does) }]
}

/// Whether the passive's `seconds` are the wait it keeps for each enemy.
fn on_each(kit: &Kit, seconds: f64, rank: u8) -> bool {
    let passive = kit.abilities.iter().filter(|a| a.slot == Slot::P);
    passive.filter_map(|a| cooldown::at(&a.target_cooldown, rank)).any(|each| each == seconds)
}

/// The moment that sets something off, where it is not only for what hits an enemy.
pub(crate) fn event(ctx: &Ctx, counted: &[Trigger]) -> Event {
    let events = words::counted(&ctx.who.casts, counted);
    match counted {
        [Trigger::Takedown] => Event::Takedown,
        [Trigger::Attacked] => Event::Hurt(combat::Against::All),
        // The passive has no key: what it does to an enemy follows the champion's casts.
        [Trigger::Hit(Slot::P) | Trigger::Cast(Slot::P)] if events == Default::default() => {
            Event::Cast(ctx.who.casts.own())
        }
        // A cast counts whether or not it hits anyone.
        [Trigger::AnyCast | Trigger::Cast(_), ..] if !events.attacks => Event::Cast(events.abilities),
        _ => Event::Counted(events),
    }
}

/// The passive's own cooldown after what gives it back: `seconds` off for each time something
/// that happens at a steady pace does.
pub(crate) fn shortened(ctx: &Ctx, kit: &Kit, cooldown: f64) -> f64 {
    let (mut faster, mut renewed) = (1.0, 0.0);
    for refund in kit.abilities.iter().filter(|a| a.slot == Slot::P).flat_map(|a| &a.refunds) {
        match (refund.refund.what, &refund.refund.seconds, &refund.refund.share) {
            (Refunded::Itself, Some(seconds), _) => {
                faster += cooldown::rate(ctx, &[refund.on]) * number(ctx, seconds, 1);
            }
            (Refunded::Itself, None, Some(share)) => {
                renewed += cooldown::rate(ctx, &[refund.on]) * number(ctx, share, 1).clamp(0.0, 1.0);
            }
            _ => {}
        }
    }
    let wait = cooldown / faster;
    // The mean of a wait that ends early at any moment, so many times a second.
    if renewed > 0.0 {
        (1.0 - (-renewed * wait).exp()) / renewed
    } else {
        wait
    }
}

pub(crate) fn lifeline(ctx: &Ctx, below: f64, cooldown: f64, given: &[Hit], rank: u8) -> Effect {
    let whole = |kind: HitKind| {
        let of_kind = given.iter().filter(|hit| hit.kind == kind);
        of_kind
            .map(|hit| lower(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank)))
            .reduce(crate::formula::sum)
            .unwrap_or_default()
    };
    let given_for = given.iter().filter_map(|hit| Some(number(ctx, hit.seconds.as_ref()?, rank))).reduce(f64::max);
    Effect::Lifeline {
        cooldown,
        below,
        shield: whole(HitKind::Shield),
        heal: whole(HitKind::Heal),
        seconds: given_for.unwrap_or(guess::SHIELD_SECONDS),
        magic_only: given.iter().any(|hit| hit.magic_only),
    }
}

/// It is a share of the damage dealt at the same moment.
pub(crate) fn of_what_was_dealt(formula: &Formula) -> bool {
    let dealt = |factor: &Factor| matches!(factor, Factor::Stat(of) if of.stat == Stat::DamageDealt);
    formula.terms.iter().any(|term| term.factors.iter().any(dealt))
}
