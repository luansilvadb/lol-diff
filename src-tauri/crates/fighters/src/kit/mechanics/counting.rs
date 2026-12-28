//! Every so many attacks or abilities, and what builds up one by one.

use combat::{Aim, Bonus, Condition, Counted, Effect, Event, Rule, Strike};
use gamedata::kit::{Hit, Kit, Mechanic, Slot, Timing, Trigger, When};

use super::counts::{self, stacking};
use super::{again, event, takedowns, PASSIVE};
use crate::context::Ctx;
use crate::formula::number;
use crate::kit::{allies, boost, control, cooldown, hits, rank, repeats, shared};
use crate::words;

pub(super) fn every(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    match mechanic {
        Mechanic::EveryNth {
            counted,
            every,
            hits: dealt,
            per_stack,
            controls,
            boosts,
            per_attack,
            target_wait,
            attack_in,
        } => {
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
            let dealt_after = repeats::spaced(ctx, counted, every, wait) * sooner(ctx, kit, every);
            let mut out = Vec::new();
            let struck = hits::strikes(ctx, dealt, rank, dealt_after * allies::touched(ctx, kit, dealt));
            let before = hits::strikes(ctx, per_stack, rank, 1.0);
            if !struck.is_empty() || !before.is_empty() || crowd != combat::Crowd::default() {
                let per_target = repeats::counts_each(counted);
                if per_target {
                    out.extend(repeats::repeated(casts, counted));
                }
                out.push(Effect::EveryNth {
                    counted: events,
                    every,
                    per_target,
                    hits: struck,
                    per_stack: before,
                    crowd,
                });
                out.extend(counts::ready(kit, events, every));
                let share = attack_in.map(|one_in| 1.0 / f64::from(one_in.max(1)));
                out.extend(share.map(|share| Effect::Rule(Rule::AttacksCount { counted: events, share })));
            }
            out.extend(again::from(ctx, dealt, counted, f64::from(every)));
            let mut packets = hits::aid(ctx, kit, None, dealt, rank);
            for raised in boosts {
                let seconds = boost::seconds(ctx, raised.duration.as_ref(), rank, crate::guess::LASTING_SECONDS);
                packets.extend(boost::timed(ctx, PASSIVE, raised, rank, seconds));
            }
            // It has no count of its own there: it goes off as often as the count would allow.
            let pace = (f64::from(every) / cooldown::rate(ctx, counted).max(0.1)).max(wait);
            out.extend(takedowns::fill(counted, &packets));
            if !packets.is_empty() {
                out.extend(hits::whenever(event(ctx, counted), pace, packets));
            }
            out
        }
        Mechanic::Empower { counted, every } => empowered(ctx, kit, counted, *every),
        _ => Vec::new(),
    }
}

/// How many times as often a count of `every` is full, for the part of the fight in which a key makes
/// it a shorter one.
fn sooner(ctx: &Ctx, kit: &Kit, every: u8) -> f64 {
    let more = kit.mechanics.iter().filter_map(|mechanic| match mechanic {
        Mechanic::CountsSooner { slot, seconds, every: fewer } => {
            let rank = ctx.who.rank(*slot);
            let there = cooldown::uptime(kit, rank, *slot, number(ctx, seconds, rank.max(1)));
            Some(there * (f64::from(every) / f64::from((*fewer).max(1)) - 1.0).max(0.0))
        }
        _ => None,
    });
    1.0 + more.sum::<f64>()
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
    let mut out: Vec<Effect> = crate::kit::again::aid(ctx, kit, counted, every).into_iter().collect();
    let (hits, per_stack, crowd) = (extra, Vec::new(), crate::kit::again::crowd(ctx, kit));
    if !hits.is_empty() || crowd != combat::Crowd::default() {
        let counted = words::counted(&ctx.who.casts, counted);
        out.push(Effect::EveryNth { counted, every, per_target: false, hits, per_stack, crowd });
        out.extend(counts::ready(kit, counted, every));
    }
    out
}

pub(super) fn stacks(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    match mechanic {
        Mechanic::Stacking { counted, boosts, seconds, .. } if counted[..] == [Trigger::Takedown] => {
            takedowns::raise(ctx, boosts, *seconds, rank).into_iter().collect()
        }
        Mechanic::Stacking { counted, max, boosts, seconds, toward } => {
            let mut each = Bonus::default();
            let mut packets = Vec::new();
            for raised in boosts {
                let amount = number(ctx, &raised.amount, rank);
                let stacks = words::boost(raised.stat).is_some_and(|stat| words::stack(&mut each, stat, amount));
                if !stacks {
                    packets.extend(boost::timed(ctx, PASSIVE, raised, rank, crate::guess::LASTING_SECONDS));
                }
            }
            let mut held = stacking(ctx, counted, f64::from(*max), *seconds, each);
            if let (Some(_), Effect::Stacks(stacks)) = (toward, &mut held) {
                stacks.per_cast += crate::guess::DASHES_TOWARD;
            }
            let mut out = vec![held];
            let events = words::counted(&ctx.who.casts, counted);
            out.extend(hits::whenever(Event::Counted(events), crate::guess::LASTING_SECONDS, packets));
            out
        }
        Mechanic::AtMaxStacks { counted, max, seconds, hits: dealt, .. } => {
            // What comes by the second does so by itself, around; the rest comes with each attack.
            let (on, does) = match aura(ctx, dealt, rank) {
                Some(aura) => (Event::Every, aura),
                None => (Event::Counted(Counted::ATTACKS), attack_with(ctx, dealt, rank)),
            };
            let (does, when) = (Box::new(does), vec![Condition::StacksFull]);
            let stacks = stacking(ctx, counted, f64::from(*max), *seconds, Bonus::default());
            vec![stacks, Effect::Triggered { on, when, does }]
        }
        Mechanic::Building { counted, max, hits: dealt, .. } => {
            let most = max.map_or(100.0, f64::from);
            let mut out = vec![stacking(ctx, counted, most, 0.0, Bonus::default())];
            for hit in dealt {
                if let Some(kind) = words::damage(hit.kind) {
                    let per_stack = number(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank)) * hit.count;
                    let damage = combat::Formula { per_stack, ..Default::default() };
                    out.push(Effect::OnHit(combat::Strike { kind, damage, crit: hits::crits(hit) }));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Damage with an interval of its own, dealt to whoever is near as long as the stacks are full.
fn aura(ctx: &Ctx, dealt: &[Hit], rank: u8) -> Option<combat::Ability> {
    let every = |hit: &Hit| match hit.timing {
        Timing::Every { interval, .. } => Some(interval),
        _ => None,
    };
    let interval = dealt.iter().map(every).collect::<Option<Vec<_>>>()?.into_iter().reduce(f64::max)?;
    let mut does = attack_with(ctx, dealt, rank);
    does.cooldown = interval;
    does.packets.iter_mut().for_each(|packet| packet.aim = Aim::Around { radius: crate::guess::AURA });
    Some(does)
}

fn attack_with(ctx: &Ctx, dealt: &[Hit], rank: u8) -> combat::Ability {
    let way = hits::Way { rank, ..Default::default() };
    let instant = |hit: &Hit| Hit { timing: Timing::Instant, ..hit.clone() };
    let packets = dealt.iter().map(|hit| hits::packet(ctx, &instant(hit), &way, 1.0)).collect();
    combat::Ability { packets, range: crate::guess::FAR, ..Default::default() }
}
