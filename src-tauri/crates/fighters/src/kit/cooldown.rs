//! How often a key can be used: its cooldown or charges, what it waits for instead of one, and
//! what shortens it.

use gamedata::kit::{Ability, Charges, Kit, Mechanic, Slot, Timing, Trigger, When};

use super::carried;
use super::earned;
use super::hits::Way;
use super::keys::Key;
use super::ramps;
use super::rank;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};

pub(super) fn at(list: &[f64], rank: u8) -> Option<f64> {
    list.get(usize::from(rank.max(1)) - 1).or(list.last()).copied()
}

/// What the key's own sheet says of it.
pub(super) fn own(ctx: &Ctx, key: &Key, way: &Way, out: &mut combat::Ability) {
    let (sheet, rank) = (key.sheet, key.rank);
    let own = wait(sheet, rank) * at(&sheet.cooldown_share_by_level, ctx.who.level).unwrap_or(1.0);
    out.cooldown = own;
    if stays_on(sheet, rank, way) {
        // The seconds before it may be switched again are no pace: it burns on, and one use of it is
        // as long as it is counted for. No haste makes it burn faster.
        out.cooldown = guess::TOGGLE_SECONDS * (1.0 + earned::haste(ctx, key.slot) / 100.0);
    } else if own <= 0.0 && sheet.charges.is_none() {
        out.cooldown = without(ctx, key, way);
    }
}

fn wait(sheet: &Ability, rank: u8) -> f64 {
    at(&sheet.cooldown, rank).unwrap_or(0.0).max(at(&sheet.target_cooldown, rank).unwrap_or(0.0))
}

/// Switched on and left on: it burns until stopped, and may either be switched again at once or is
/// paid for by the second, whatever the wait after it is switched off.
pub(super) fn stays_on(sheet: &Ability, rank: u8, way: &Way) -> bool {
    let quick = wait(sheet, rank) <= guess::TOGGLE_SECONDS && sheet.charges.is_none();
    way.seconds.is_none() && burns_until_stopped(sheet) && (quick || sheet.upkeep.is_some())
}

/// What burns with no end and can neither be switched again soon nor be paid for by the second goes
/// on for as long as the fight does.
pub(super) fn outlasts_fight(sheet: &Ability, rank: u8) -> bool {
    wait(sheet, rank) > guess::TOGGLE_SECONDS && sheet.upkeep.is_none() && burns_until_stopped(sheet)
}

pub(super) fn set(ctx: &Ctx, kit: &Kit, key: &Key, way: &Way, out: &mut combat::Ability) {
    let (sheet, rank) = (key.sheet, key.rank);
    own(ctx, key, way, out);
    match &sheet.charges {
        Some(charges) if at(&charges.recharge, rank).is_some_and(|seconds| seconds > 0.0) => {
            charged(ctx, kit, key, charges, out.cooldown, out);
        }
        _ if out.cooldown <= 0.0 => out.cooldown = without(ctx, key, way),
        _ => {}
    }
    out.cooldown = earned::cooldown(ctx, kit, key, way, (out.cooldown, out.cast_time));
    for mechanic in &kit.mechanics {
        out.cooldown = match mechanic {
            Mechanic::During { slot, seconds, on, cooldown_less: Some(less), .. }
                if on.contains(&Trigger::Cast(key.slot)) =>
            {
                let lasts = seconds
                    .as_ref()
                    .map_or(guess::LASTING_SECONDS, |given| number(ctx, given, ctx.who.rank(*slot).max(1)));
                let left = 1.0 - number(ctx, less, rank::shorter(ctx.who, kit, less, (key.slot, *slot))).min(0.95);
                // It is used that much more often for part of the fight: the paces add up, the
                // waits do not.
                let part = uptime(kit, ctx.who.rank(*slot), *slot, lasts);
                out.cooldown / (1.0 - part + part / left)
            }
            Mechanic::QuickerBy { slot, name, every, less } if *slot == key.slot => {
                let Some(count) = ctx.count(name) else {
                    ctx.note(|| LeftOut::new(format!("{slot:?}"), format!("sooner by {name}"), Why::UnknownCount, 0.0));
                    continue;
                };
                // Each step takes its share of what the ones before left.
                let steps = (count / f64::from((*every).max(1))).floor();
                out.cooldown * (1.0 - number(ctx, less, rank).clamp(0.0, 0.99)).powf(steps)
            }
            _ => ramps::wait(ctx, key, mechanic, out.cooldown),
        };
    }
}

/// The share of a fight that something lasting `lasts` seconds from each cast of `slot` is there: it
/// is cast as the fight starts if it has come back since the last one, and again when it does.
pub(super) fn uptime(kit: &Kit, rank: u8, slot: Slot, lasts: f64) -> f64 {
    if rank == 0 {
        return 0.0;
    }
    let combat::Tuning { fight_seconds: fight, between_fights, .. } = Default::default();
    let own = kit.abilities.iter().find(|a| a.slot == slot).and_then(|a| at(&a.cooldown, rank));
    let wait = own.unwrap_or(lasts).max(lasts).max(0.1);
    let uses = (0..).map(|n| fight - f64::from(n) * wait).take_while(|left| *left > 0.0);
    let there: f64 = uses.map(|left| lasts.clamp(0.0, left)).sum();
    there / fight * (between_fights / wait).min(1.0)
}

/// How many charges the key holds at `rank`.
pub(super) fn held(sheet: &Ability, rank: u8) -> Option<u8> {
    let by_rank = &sheet.charges_by_rank;
    let given = by_rank.get(usize::from(rank.max(1)) - 1).or(by_rank.last()).copied();
    given.or(sheet.charges.as_ref().map(|charges| charges.max))
}

fn charged(ctx: &Ctx, kit: &Kit, key: &Key, charges: &Charges, own: f64, out: &mut combat::Ability) {
    let recharge = at(&charges.recharge, key.rank).unwrap_or(own);
    let held = held(key.sheet, key.rank).unwrap_or(charges.max);
    let all_at_once = |m: &Mechanic| match m {
        Mechanic::SpendsCharges { slot, gained_by } if *slot == key.slot => Some(carried::charges(ctx, kit, gained_by)),
        _ => None,
    };
    if let Some(more) = kit.mechanics.iter().find_map(all_at_once) {
        // Its hits are counted once for each charge, so it waits for all of them.
        let each = recharge / (1.0 + recharge * more);
        out.cooldown = own.max(each * f64::from(held.max(1)));
        return;
    }
    out.cooldown = recharge;
    out.charges = held;
    // The pause between two of them, which no haste shortens.
    out.charge_wait = own;
}

/// Whether it goes on for as long as the champion wants it to.
fn burns_until_stopped(sheet: &Ability) -> bool {
    let mut lasting = sheet.hits.iter().filter(|hit| hit.when == When::Always);
    lasting.any(|hit| matches!(hit.timing, Timing::Every { seconds: None, .. }))
}

/// Seconds between uses of something the sheet gives no cooldown.
fn without(ctx: &Ctx, key: &Key, way: &Way) -> f64 {
    let always = || key.sheet.hits.iter().filter(|hit| hit.when == When::Always);
    // One that has a cooldown at the ranks before this has none left: it goes on without a pause,
    // which no haste shortens.
    let endless = key.sheet.cooldown.iter().any(|wait| *wait > 0.0);
    if let Some(seconds) = way.seconds.or_else(|| channeled(ctx, key).filter(|_| endless)) {
        let haste = ctx.stats().ability_haste;
        return if endless { seconds * (1.0 + haste / 100.0) } else { seconds + guess::BETWEEN_USES };
    }
    if burns_until_stopped(key.sheet) {
        return guess::TOGGLE_SECONDS;
    }
    if always().any(|hit| hit.timing == Timing::Instant) {
        // It takes the place of the attack, at the pace of one; haste does not shorten that.
        let stats = ctx.stats();
        return (1.0 + stats.ability_haste / 100.0) / stats.attack_speed.max(0.2);
    }
    guess::BETWEEN_USES
}

/// How long the longest thing it keeps doing goes on for, where the sheet says.
fn channeled(ctx: &Ctx, key: &Key) -> Option<f64> {
    let timed = key.sheet.hits.iter().filter(|hit| hit.when == When::Always);
    let seconds = timed.filter_map(|hit| match &hit.timing {
        Timing::Every { seconds: Some(seconds), .. } => Some(number(ctx, seconds, key.rank)),
        _ => None,
    });
    seconds.filter(|seconds| *seconds < guess::WHOLE_FIGHT).reduce(f64::max)
}

/// How many of `triggers` happen in a second of fighting.
pub(crate) fn rate(ctx: &Ctx, triggers: &[Trigger]) -> f64 {
    let casts = &ctx.who.casts;
    let any = |trigger: &Trigger| matches!(trigger, Trigger::AnyCast | Trigger::AbilityHit);
    // One listed twice counts for two.
    let each = |trigger: &Trigger| match trigger {
        Trigger::Attack => ctx.stats().attack_speed,
        Trigger::Attacked => 1.0,
        Trigger::Cast(slot) | Trigger::Hit(slot) if !triggers.iter().any(any) => casts.paces[*slot as usize],
        _ => 0.0,
    };
    let every = if triggers.iter().any(any) { casts.hits_per_second } else { 0.0 };
    triggers.iter().map(each).sum::<f64>() + every
}
