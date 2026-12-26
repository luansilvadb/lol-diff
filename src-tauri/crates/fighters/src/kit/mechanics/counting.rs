//! Every so many attacks or abilities, and what builds up one by one.

use combat::{Bonus, Condition, Counted, Effect, Event, Strike};
use gamedata::kit::{Hit, Kit, Mechanic, Slot, Trigger, When};

use super::{again, event, PASSIVE};
use crate::context::Ctx;
use crate::formula::number;
use crate::kit::{boost, control, cooldown, hits, rank, shared};
use crate::words;

pub(super) fn every(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    match mechanic {
        Mechanic::EveryNth { counted, every, hits: dealt, per_stack, controls, boosts, per_attack, target_wait } => {
            let events = words::counted(casts, counted);
            // An attack that lands more than once gets there sooner.
            let one = f64::from(per_attack.unwrap_or(1).max(1));
            let every = (f64::from(*every) / one).round().clamp(1.0, 255.0) as u8;
            let crowd = control::held(ctx, PASSIVE, controls, rank).crowd();
            let wait = target_wait.as_ref().map_or(0.0, |wait| number(ctx, wait, rank));
            let mut does = attack_with(ctx, dealt, rank);
            control::held(ctx, PASSIVE, controls, rank).join(&mut does);
            if let Some(by_all) = shared::team_count(ctx, kit, dealt, (events, every, wait), does) {
                return by_all;
            }
            let dealt_after = spaced(ctx, counted, every, wait);
            let mut out = Vec::new();
            let struck = hits::strikes(ctx, dealt, rank, dealt_after);
            let before = hits::strikes(ctx, per_stack, rank, 1.0);
            if !struck.is_empty() || !before.is_empty() || crowd != combat::Crowd::default() {
                let per_target = counted.contains(&Trigger::Attack);
                out.push(Effect::EveryNth {
                    counted: events,
                    every,
                    per_target,
                    hits: struck,
                    per_stack: before,
                    crowd,
                });
            }
            out.extend(again::from(ctx, dealt, counted, f64::from(every)));
            let mut packets = hits::aid(ctx, kit, None, dealt, rank);
            for raised in boosts {
                let seconds = boost::seconds(ctx, raised.duration.as_ref(), rank, crate::guess::LASTING_SECONDS);
                packets.extend(boost::timed(ctx, PASSIVE, raised, rank, seconds));
            }
            // It has no count of its own there: it goes off as often as the count would allow.
            let pace = (f64::from(every) / cooldown::rate(ctx, counted).max(0.1)).max(wait);
            if !packets.is_empty() {
                out.extend(hits::whenever(event(ctx, counted), pace, packets));
            }
            out
        }
        Mechanic::Empower { counted, every } => empowered(ctx, kit, counted, *every),
        _ => Vec::new(),
    }
}

/// The share of the hits left when a target cannot be counted on again for `wait` seconds.
fn spaced(ctx: &Ctx, counted: &[Trigger], every: u8, wait: f64) -> f64 {
    if wait <= 0.0 {
        return 1.0;
    }
    let takes = f64::from(every) / cooldown::rate(ctx, counted).max(0.1);
    takes / takes.max(wait)
}

/// The next basic ability also does its conditional part: on average, one basic ability's worth.
fn empowered(ctx: &Ctx, kit: &Kit, counted: &[Trigger], every: u8) -> Vec<Effect> {
    let mut extra: Vec<Strike> = Vec::new();
    let mut keys = 0.0;
    for ability in kit.abilities.iter().filter(|a| matches!(a.slot, Slot::Q | Slot::W | Slot::E)) {
        let rank = ctx.who.rank(ability.slot);
        let only: Vec<Hit> = ability
            .hits
            .iter()
            .filter(|hit| hit.when == When::IfCondition)
            .map(|hit| Hit { when: When::Always, ..hit.clone() })
            .collect();
        if rank > 0 && ability.form.is_none() {
            keys += 1.0;
            extra.extend(hits::strikes(ctx, &only, rank, 1.0));
        }
    }
    for strike in &mut extra {
        strike.damage = crate::formula::scaled(std::mem::take(&mut strike.damage), 1.0 / f64::max(keys, 1.0));
    }
    if extra.is_empty() {
        return Vec::new();
    }
    let counted = words::counted(&ctx.who.casts, counted);
    let (hits, per_stack, crowd) = (extra, Vec::new(), combat::Crowd::default());
    vec![Effect::EveryNth { counted, every, per_target: false, hits, per_stack, crowd }]
}

pub(super) fn stacks(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    match mechanic {
        Mechanic::Stacking { counted, max, boosts, .. } => {
            let mut each = Bonus::default();
            let mut packets = Vec::new();
            for raised in boosts {
                let amount = number(ctx, &raised.amount, rank);
                let stacks = words::boost(raised.stat).is_some_and(|stat| words::stack(&mut each, stat, amount));
                if !stacks {
                    packets.extend(boost::timed(ctx, PASSIVE, raised, rank, crate::guess::LASTING_SECONDS));
                }
            }
            let mut out = vec![stacking(counted, f64::from(*max), each)];
            let events = words::counted(&ctx.who.casts, counted);
            out.extend(hits::whenever(Event::Counted(events), crate::guess::LASTING_SECONDS, packets));
            out
        }
        Mechanic::AtMaxStacks { counted, max, hits: dealt, .. } => {
            let on = Event::Counted(Counted::ATTACKS);
            let does = Box::new(attack_with(ctx, dealt, rank));
            let when = vec![Condition::StacksFull];
            vec![stacking(counted, f64::from(*max), Bonus::default()), Effect::Triggered { on, when, does }]
        }
        Mechanic::Building { counted, max, hits: dealt, .. } => {
            let most = max.map_or(100.0, f64::from);
            let mut out = vec![stacking(counted, most, Bonus::default())];
            for hit in dealt {
                if let Some(kind) = words::damage(hit.kind) {
                    let per_stack = number(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank)) * hit.count;
                    let damage = combat::Formula { per_stack, ..Default::default() };
                    out.push(Effect::OnHit { kind, damage });
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

fn attack_with(ctx: &Ctx, dealt: &[Hit], rank: u8) -> combat::Ability {
    let way = hits::Way { rank, ..Default::default() };
    let instant = |hit: &Hit| Hit { timing: gamedata::kit::Timing::Instant, ..hit.clone() };
    let packets = dealt.iter().map(|hit| hits::packet(ctx, &instant(hit), &way, 1.0)).collect();
    combat::Ability { packets, range: crate::guess::FAR, ..Default::default() }
}

pub(crate) fn stacking(counted: &[Trigger], max: f64, each: Bonus) -> Effect {
    let gained = |yes: bool| if yes { 1.0 } else { 0.0 };
    let by_cast =
        |t: &Trigger| matches!(t, Trigger::Cast(_) | Trigger::Hit(_) | Trigger::AnyCast | Trigger::AbilityHit);
    Effect::Stacking {
        per_attack: gained(counted.contains(&Trigger::Attack)),
        per_cast: gained(counted.iter().any(by_cast)),
        per_second: if counted.contains(&Trigger::Attacked) { crate::guess::HURT_STACKS_PER_SECOND } else { 0.0 },
        max,
        each,
    }
}
