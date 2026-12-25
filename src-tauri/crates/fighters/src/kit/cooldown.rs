//! How often a key can be used: its cooldown or charges, what it waits for instead of one, and
//! what shortens it.

use gamedata::kit::{Ability, Charges, Kit, Mechanic, Slot, Timing, Trigger, When};

use super::hits::Way;
use super::keys::Key;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};

pub(super) fn at(list: &[f64], rank: u8) -> Option<f64> {
    list.get(usize::from(rank.max(1)) - 1).or(list.last()).copied()
}

pub(super) fn set(ctx: &Ctx, kit: &Kit, key: &Key, way: &Way, out: &mut combat::Ability) {
    let (sheet, rank) = (key.sheet, key.rank);
    let own = at(&sheet.cooldown, rank).unwrap_or(0.0).max(at(&sheet.target_cooldown, rank).unwrap_or(0.0));
    out.cooldown = own;
    match &sheet.charges {
        Some(charges) if at(&charges.recharge, rank).is_some_and(|seconds| seconds > 0.0) => {
            charged(kit, key, charges, own, out);
        }
        _ if own <= 0.0 => out.cooldown = without(ctx, key, way),
        _ => {}
    }
    for mechanic in &kit.mechanics {
        out.cooldown = match mechanic {
            Mechanic::Gate { slot, counted, count } | Mechanic::Charged { slot, counted, count, .. }
                if *slot == key.slot =>
            {
                out.cooldown.max(f64::from(*count) / rate(ctx, counted).max(0.05))
            }
            Mechanic::During { slot, seconds, on, cooldown_less: Some(less), .. }
                if on.contains(&Trigger::Cast(key.slot)) =>
            {
                let by = ctx.who.rank(*slot).max(1);
                let lasts = seconds.as_ref().map_or(guess::LASTING_SECONDS, |given| number(ctx, given, by));
                out.cooldown * (1.0 - number(ctx, less, by).clamp(0.0, 1.0) * uptime(ctx, kit, *slot, lasts))
            }
            Mechanic::QuickerBy { slot, name, every, less } if *slot == key.slot => {
                let Some(count) = ctx.who.count(name) else {
                    ctx.note(|| LeftOut::new(format!("{slot:?}"), format!("sooner by {name}"), Why::UnknownCount, 0.0));
                    continue;
                };
                // Each step takes its share of what the ones before left.
                let steps = (count / f64::from((*every).max(1))).floor();
                out.cooldown * (1.0 - number(ctx, less, rank).clamp(0.0, 0.99)).powf(steps)
            }
            _ => out.cooldown,
        };
    }
}

/// The share of a fight that something lasting `lasts` seconds from each cast of `slot` is there.
pub(super) fn uptime(ctx: &Ctx, kit: &Kit, slot: Slot, lasts: f64) -> f64 {
    let rank = ctx.who.rank(slot).max(1);
    let wait = kit.abilities.iter().find(|a| a.slot == slot).and_then(|a| at(&a.cooldown, rank));
    (lasts / wait.unwrap_or(lasts).max(lasts).max(0.1)).min(1.0)
}

/// How many charges the key holds at `rank`.
pub(super) fn held(sheet: &Ability, rank: u8) -> Option<u8> {
    let by_rank = &sheet.charges_by_rank;
    let given = by_rank.get(usize::from(rank.max(1)) - 1).or(by_rank.last()).copied();
    given.or(sheet.charges.as_ref().map(|charges| charges.max))
}

fn charged(kit: &Kit, key: &Key, charges: &Charges, own: f64, out: &mut combat::Ability) {
    let recharge = at(&charges.recharge, key.rank).unwrap_or(own);
    let held = held(key.sheet, key.rank).unwrap_or(charges.max);
    let all_at_once = |m: &Mechanic| matches!(m, Mechanic::SpendsCharges { slot, .. } if *slot == key.slot);
    if kit.mechanics.iter().any(all_at_once) {
        // Its hits are counted once for each charge, so it waits for all of them.
        out.cooldown = own.max(recharge * f64::from(held.max(1)));
        return;
    }
    out.cooldown = recharge;
    out.charges = held;
}

/// Seconds between uses of something the sheet gives no cooldown.
fn without(ctx: &Ctx, key: &Key, way: &Way) -> f64 {
    let always = || key.sheet.hits.iter().filter(|hit| hit.when == When::Always);
    if let Some(seconds) = way.seconds {
        return seconds + guess::BETWEEN_USES;
    }
    if always().any(|hit| matches!(hit.timing, Timing::Every { seconds: None, .. })) {
        return guess::TOGGLE_SECONDS;
    }
    if always().any(|hit| hit.timing == Timing::Instant) {
        // It takes the place of the attack, at the pace of one; haste does not shorten that.
        let stats = ctx.stats();
        return (1.0 + stats.ability_haste / 100.0) / stats.attack_speed.max(0.2);
    }
    guess::BETWEEN_USES
}

/// How many of `triggers` happen in a second of fighting.
pub(crate) fn rate(ctx: &Ctx, triggers: &[Trigger]) -> f64 {
    let casts = &ctx.who.casts;
    let mut rate = 0.0;
    if triggers.contains(&Trigger::Attack) {
        rate += ctx.stats().attack_speed;
    }
    if triggers.iter().any(|t| *t != Trigger::Attack && !matches!(t, Trigger::Takedown | Trigger::Attacked)) {
        rate += casts.hits_per_second;
    }
    if triggers.contains(&Trigger::Attacked) {
        rate += 1.0;
    }
    rate
}
