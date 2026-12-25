//! Keys that have to be earned: they open with so many attacks or hits, and none of those has been
//! made when a fight starts.

use combat::Effect;
use gamedata::kit::{Kit, Mechanic, Slot, Trigger};

use super::cooldown::rate;
use super::hits::Way;
use super::keys::Key;
use crate::context::Ctx;
use crate::words;

/// Times a key's own cooldown is longer than what earns it, from which the cooldown is the wait and
/// the rest only holds the key back for a moment.
const LONG_WAIT: f64 = 2.0;
/// What earns a key happens this often at least: a takedown, in a fight.
const SELDOM: f64 = 0.05;
/// The simulator opens a key bit by bit as what it waits for builds up, and one that waits for
/// several at once only as far as each is: so many alike keep it shut until nearly all is there.
const GATES: usize = 3;

/// What opens a key.
struct Price<'a> {
    counted: &'a [Trigger],
    count: f64,
    /// Each has to be unlike the one before it.
    unlike: bool,
}

fn price(kit: &Kit, slot: Slot) -> Option<Price<'_>> {
    let (counted, count, unlike) = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Gate { slot: of, counted, count } if *of == slot => Some((counted, *count, true)),
        Mechanic::Charged { slot: of, counted, count, .. } if *of == slot => Some((counted, *count, false)),
        _ => None,
    })?;
    // One listed twice leaves two each time.
    let times = |trigger: &Trigger| counted.iter().filter(|other| *other == trigger).count();
    let at_once = counted.iter().map(times).min().unwrap_or(1).max(1);
    Some(Price { counted, count: f64::from(count) / at_once as f64, unlike })
}

/// Seconds to earn it.
fn earning(ctx: &Ctx, price: &Price) -> f64 {
    let mut distinct = price.counted.to_vec();
    distinct.dedup();
    let pace = rate(ctx, &distinct);
    // Of what comes in no order, one follows another of its kind as often as it is all there is.
    let casts = &ctx.who.casts;
    let alike = |own: f64| (own / pace.max(SELDOM)).powi(2);
    let kept = if price.unlike && distinct.contains(&Trigger::Attack) {
        1.0 - alike(ctx.stats().attack_speed) - casts.paces.iter().map(|own| alike(*own)).sum::<f64>()
    } else {
        1.0
    };
    price.count / (pace * kept.max(0.0)).max(SELDOM)
}

/// The cooldown of a key with one of its own of `own`: from one use to the next it is earned again,
/// which does not start while what the last one gave is there, and which no haste shortens.
pub(super) fn cooldown(ctx: &Ctx, kit: &Kit, key: &Key, way: &Way, (own, cast_time): (f64, f64)) -> f64 {
    let Some(price) = price(kit, key.slot) else { return own };
    let cycle = earning(ctx, &price) + way.seconds.unwrap_or(0.0).max(cast_time);
    if own > LONG_WAIT * cycle {
        return own;
    }
    own.max(cycle * (1.0 + haste(ctx, key.slot) / 100.0))
}

fn haste(ctx: &Ctx, slot: Slot) -> f64 {
    let known = ctx.known();
    let more = if slot == Slot::R { known.ultimate_haste } else { known.basic_haste };
    (known.stats.ability_haste + more).clamp(0.0, combat::pace::MAX_HASTE)
}

/// What keeps the key from being there as the fight starts. A takedown leaves nothing the
/// simulator counts, and may well come from the fight before.
pub(super) fn holds_back(ctx: &Ctx, kit: &Kit, key: &Key) -> Vec<Effect> {
    let Some(price) = price(kit, key.slot).filter(|_| key.main) else { return Vec::new() };
    let mut counted = words::counted(&ctx.who.casts, price.counted);
    // What it does itself earns nothing.
    counted.abilities &= !(1 << key.index);
    if counted == Default::default() {
        return Vec::new();
    }
    let held = Effect::Stored {
        counted,
        max: price.count.ceil() as u16,
        release: Some(key.index),
        while_held: Vec::new(),
        first: Vec::new(),
        each: Vec::new(),
        at_max: Default::default(),
    };
    vec![held; GATES]
}
