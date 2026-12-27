//! What a repeat of a basic ability does besides damage: it heals and shields again, and the
//! hold that waited for the first one is sure to take.

use combat::{Crowd, Effect, Event};
use gamedata::kit::{Ability, Control, ControlKind, Hit, Kit, Slot, Trigger, When};

use super::{control, cooldown, hits};
use crate::context::Ctx;
use crate::formula::scaled;
use crate::words;

/// The basic abilities that have a rank: the repeat is one of them, on average each in turn.
fn basics<'a>(ctx: &'a Ctx, kit: &'a Kit) -> impl Iterator<Item = (&'a Ability, u8)> {
    let basic = |a: &&Ability| matches!(a.slot, Slot::Q | Slot::W | Slot::E) && a.form.is_none();
    kit.abilities.iter().filter(basic).map(|a| (a, ctx.who.rank(a.slot))).filter(|(_, rank)| *rank > 0)
}

/// The mildest of what needs something first: what the first cast leaves is what it needs.
fn sure(controls: &[Control]) -> Option<Control> {
    let order = |kind| match kind {
        ControlKind::Slow => 0,
        ControlKind::Root => 1,
        _ => 2,
    };
    let waiting = controls.iter().filter(|control| control.conditional);
    let mildest = waiting.min_by_key(|control| order(control.kind))?;
    Some(Control { conditional: false, ..mildest.clone() })
}

/// The hold of the repeat, a share of it for each ability it may be.
pub(super) fn crowd(ctx: &Ctx, kit: &Kit) -> Crowd {
    let share = 1.0 / basics(ctx, kit).count().max(1) as f64;
    let mut out = Crowd::default();
    for (ability, rank) in basics(ctx, kit) {
        let held = sure(&ability.controls).map(|found| {
            control::held(ctx, &format!("{:?}", ability.slot), std::slice::from_ref(&found), rank).crowd()
        });
        for mut control in held.iter().flat_map(|held| held.controls.clone()) {
            control.seconds *= share;
            out.controls.push(control);
        }
        for mut slow in held.iter().flat_map(|held| held.slows.clone()) {
            slow.seconds *= share;
            out.slows.push(slow);
        }
    }
    out
}

/// The heals and shields of the repeat, as often as one comes.
pub(super) fn aid(ctx: &Ctx, kit: &Kit, counted: &[Trigger], every: u8) -> Option<Effect> {
    let share = 1.0 / basics(ctx, kit).count().max(1) as f64;
    let mut packets = Vec::new();
    for (ability, rank) in basics(ctx, kit) {
        let repeated: Vec<Hit> = ability
            .hits
            .iter()
            .filter(|hit| hit.when == When::IfCondition && words::damage(hit.kind).is_none())
            .map(|hit| Hit { when: When::Always, ..hit.clone() })
            .collect();
        packets.extend(hits::aid(ctx, kit, Some(ability.slot), &repeated, rank));
    }
    packets.iter_mut().for_each(|packet| packet.amount = scaled(std::mem::take(&mut packet.amount), share));
    let pace = f64::from(every) / cooldown::rate(ctx, counted).max(0.1);
    hits::whenever(Event::Cast(words::counted(&ctx.who.casts, counted).abilities), pace, packets)
}
