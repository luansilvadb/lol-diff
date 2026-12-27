//! What a key that spends stacks gives its champion for them: the simulator keeps such stacks for
//! what hurts whom they are on.

use combat::{Effect, Event};
use gamedata::kit::{Hit, Kit, Slot, Trigger};

use crate::context::Ctx;
use crate::formula::scaled;
use crate::kit::{cooldown, hits};

/// Heals and shields for the first stack and for each of the others, by as many as a use of the
/// key finds.
pub(super) fn aid(
    ctx: &Ctx,
    kit: &Kit,
    (counted, release, max): (&[Trigger], Option<Slot>, u16),
    (first, each): (&[Hit], &[Hit]),
    rank: u8,
) -> Option<Effect> {
    let casts = &ctx.who.casts;
    let slot = release?;
    let gained = cooldown::rate(ctx, counted) / casts.paces[slot as usize].max(0.01);
    let found = gained.clamp(0.0, f64::from(max));
    let mut given = hits::aid(ctx, kit, None, first, rank);
    given.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), found.min(1.0)));
    let mut more = hits::aid(ctx, kit, None, each, rank);
    more.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), (found - 1.0).max(0.0)));
    given.extend(more);
    // Of a key with two halves, only one spends them.
    hits::whenever(Event::Cast(1 << casts.index(slot)?), 0.0, given)
}
