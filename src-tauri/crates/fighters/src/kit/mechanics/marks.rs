//! Stacks and marks left on a target.

use combat::{Bonus, Condition, Counted, Effect, Event, Hitters, Packet};
use gamedata::kit::{Hit, Kit, Mechanic, Timing, Trigger};

use super::{again, spent, PASSIVE};
use crate::context::Ctx;
use crate::formula::{number, scaled};
use crate::guess;
use crate::kit::{control, heals, hits, repeats, shared};
use crate::words;

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    match mechanic {
        Mechanic::Stored { counted, release, max, seconds, while_held, first, each, at_max, further } => {
            let mut bonus = Bonus::default();
            for raised in at_max {
                if let Some(stat) = words::boost(raised.stat) {
                    words::stack(&mut bonus, stat, number(ctx, &raised.amount, rank));
                }
            }
            let max = max.unwrap_or(u16::MAX).max(1);
            let seconds = seconds.unwrap_or(guess::MARK_SECONDS);
            // Stacks that count for less after the first: the average one of a full load.
            let share = further.map_or(1.0, |further| {
                let held = f64::from(max.min(10));
                (1.0 + further * (held - 1.0)) / held
            });
            let mut dealt = Vec::new();
            for hit in while_held {
                let per_second = share / lasting(ctx, hit, rank, seconds);
                dealt.extend(hits::strikes(ctx, std::slice::from_ref(&once(hit)), rank, per_second));
            }
            let mut out = repeats::repeated(casts, counted);
            out.push(Effect::Stored {
                counted: words::counted(casts, counted),
                max,
                release: release.and_then(|slot| casts.index(slot)),
                while_held: dealt,
                first: hits::strikes(ctx, first, rank, 1.0),
                each: hits::strikes(ctx, each, rank, 1.0),
                at_max: bonus,
            });
            out.extend(heals::of_stacks(while_held));
            out.extend(spent::aid(ctx, kit, (counted, *release, max), (first, each), rank));
            out
        }
        Mechanic::Mark { applied, spent, seconds, hits: dealt, controls } => {
            let crowd = control::held(ctx, PASSIVE, controls, rank).crowd();
            let struck = hits::strikes(ctx, dealt, rank, 1.0);
            // The blow that spends a mark comes once for each time it is left.
            let blows = spent.contains(&Trigger::Attack).then(|| again::from(ctx, dealt, applied, 1.0)).flatten();
            let spent = words::counted(casts, spent);
            let mut out = vec![Effect::Mark {
                applied: words::counted(casts, applied),
                spent,
                seconds: seconds.unwrap_or(guess::MARK_SECONDS),
                hits: struck,
                crowd,
            }];
            out.extend(blows);
            let marking = (words::counted(casts, applied), spent, seconds.unwrap_or(guess::MARK_SECONDS));
            out.extend(paid(kit, marking, hits::aid(ctx, kit, None, dealt, rank)));
            out
        }
        Mechanic::Primed { counted, needs, seconds, on, hits: dealt, controls } => {
            primed(ctx, (counted, *needs, *seconds, on), dealt, controls, rank)
        }
        _ => Vec::new(),
    }
}

/// What spending a mark gives back, which takes a mark there to spend.
fn paid(kit: &Kit, (applied, spent, seconds): (Counted, Counted, f64), aid: Vec<Packet>) -> Vec<Effect> {
    if aid.is_empty() {
        return Vec::new();
    }
    // Left and spent by the same blows: only every second one on an enemy finds it there.
    if applied == spent {
        let on = Event::Nth { counted: spent, by: Hitters::Holder, every: 2, within: seconds, rest: 0.0 };
        return hits::whenever(on, guess::MARK_SECONDS, aid).into_iter().collect();
    }
    let tag = shared::numbered(&format!("{}:mark", kit.champion));
    let left = hits::whenever(Event::Counted(applied), 0.0, vec![shared::mark(tag, seconds)]);
    let mut back = hits::whenever(Event::Counted(spent), guess::MARK_SECONDS, aid);
    if let Some(Effect::Triggered { when, .. }) = &mut back {
        when.push(Condition::Tagged { tag });
    }
    left.into_iter().chain(back).collect()
}

/// `needs` stacks of `counted`, all spent by one of `on`.
fn primed(
    ctx: &Ctx,
    (counted, needs, seconds, on): (&[Trigger], u8, Option<f64>, &[Trigger]),
    dealt: &[Hit],
    controls: &[gamedata::kit::Control],
    rank: u8,
) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    let crowd = control::held(ctx, PASSIVE, controls, rank).crowd();
    let hits = hits::strikes(ctx, dealt, rank, 1.0);
    // A trigger listed twice leaves two.
    let twice = counted.iter().enumerate().any(|(n, trigger)| counted[..n].contains(trigger));
    let needs = if twice { needs.div_ceil(2) } else { needs };
    let (applied, spent) = (words::counted(casts, counted), words::counted(casts, on));
    if needs <= 1 {
        let seconds = seconds.unwrap_or(guess::MARK_SECONDS);
        return vec![Effect::Mark { applied, spent, seconds, hits, crowd }];
    }
    let counted = Counted { attacks: applied.attacks || spent.attacks, abilities: applied.abilities | spent.abilities };
    vec![Effect::EveryNth {
        counted,
        every: needs.saturating_add(1),
        per_target: true,
        hits,
        per_stack: Vec::new(),
        crowd,
    }]
}

/// How many seconds the amount of a hit that lasts is spread over.
fn lasting(ctx: &Ctx, hit: &Hit, rank: u8, held: f64) -> f64 {
    let seconds = match &hit.timing {
        Timing::Over(over) => number(ctx, over, rank),
        Timing::Every { interval, .. } => *interval,
        _ => held,
    };
    seconds.max(0.1)
}

/// The same hit without its time, which the caller spreads by itself.
fn once(hit: &Hit) -> Hit {
    Hit { timing: Timing::Instant, ..hit.clone() }
}

/// Damage that starts over each time it is set off again, `per_second` of each hit.
pub(crate) fn burn(ctx: &Ctx, applied: combat::Counted, hit: &Hit, rank: u8) -> Option<Effect> {
    let every = lasting(ctx, hit, rank, guess::MARK_SECONDS);
    let seconds = match &hit.timing {
        Timing::Every { seconds: Some(seconds), .. } => number(ctx, seconds, rank),
        Timing::Every { .. } => guess::MARK_SECONDS,
        _ => every,
    };
    let mut hits = hits::strikes(ctx, std::slice::from_ref(&once(hit)), rank, 1.0);
    for strike in &mut hits {
        strike.damage = scaled(std::mem::take(&mut strike.damage), 1.0 / every);
    }
    (!hits.is_empty()).then_some(Effect::Burn { applied, seconds, hits })
}
