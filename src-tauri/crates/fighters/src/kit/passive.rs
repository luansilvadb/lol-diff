//! The abilities nobody presses: what the sheet gives with no key, and mostly no trigger either.
//! Where nothing says when a part goes off, its kind and timing decide, and it is written down.

use combat::{Against, Aim, AllyPick, Effect, Event, Filter, Rule};
use gamedata::kit::{Ability, BoostStat, Hit, HitKind, Kit, Mechanic, Timing, When, Whom};

use super::blows::on_attacks;
use super::mechanics::{burn, of_what_was_dealt};
use super::{boost, carried, control, heals, hits, leap, passes_on, rank, shared};
use crate::context::{ordinary, Ctx};
use crate::formula::{number, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

/// The effects of one passive sheet.
pub(super) fn effects(ctx: &Ctx, kit: &Kit, sheet: &Ability) -> Vec<Effect> {
    let rank = ctx.who.rank(sheet.slot);
    let from = format!("{:?}", sheet.slot);
    let counted = hits::counting(ctx, &from, &sheet.hits, rank);
    let carried = |hit: &Hit| hit.timing == Timing::PerAttack && words::damage(hit.kind).is_some();
    let on_each: Vec<&Hit> = counted.iter().map(|(hit, _)| *hit).filter(|hit| carried(hit)).collect();
    let mut out = on_attacks(ctx, kit, sheet.slot, &on_each, rank);
    let burns = sheet.hits.iter().find(|hit| matches!(hit.timing, Timing::Over(_)) && words::damage(hit.kind).is_some());
    let burns = burns.map(|burns| (burns, burning(ctx, burns)));
    for (hit, share) in counted.into_iter().filter(|(hit, _)| !carried(hit)) {
        let guessed =
            |what: &str| ctx.note(|| LeftOut::new(&from, format!("{}: {what}", hit.source), Why::Guessed, 0.0));
        match (&hit.timing, words::damage(hit.kind).is_some()) {
            (Timing::PerAttack, _) => {
                out.extend(each_attack(ctx, kit, sheet, hit, rank));
            }
            (Timing::NextAttack, _) => {
                guessed("on the attack after each cast");
                let hits = hits::strikes(ctx, std::slice::from_ref(hit), rank, share);
                out.push(Effect::AfterCast { hits, cooldown: 0.0, crowd: Default::default() });
            }
            (Timing::Over(_) | Timing::Every { .. }, true) => {
                guessed("burns whoever is hit");
                out.extend(burn(ctx, burning(ctx, hit), hit, rank));
            }
            _ => match burns.and_then(|burns| heals::while_burning(ctx, sheet, hit, burns, rank)) {
                Some(heals) => out.push(heals),
                None => out.extend(untriggered(ctx, kit, &from, hit, rank)),
            },
        }
    }
    let held = control::held(ctx, &from, &sheet.controls, rank);
    let on_attacks = sheet.hits.iter().any(|hit| hit.timing == Timing::PerAttack && hit.when == When::Always);
    if on_attacks {
        out.extend(held.slows.iter().map(|slow| Effect::SlowOnHit { share: slow.share, seconds: slow.seconds }));
    }
    if (!on_attacks && !held.slows.is_empty()) || !held.controls.is_empty() {
        ctx.note(|| LeftOut::new(&from, "a control nothing sets off", Why::Conditional, 0.0));
    }
    out.extend(timed(ctx, &from, sheet, rank));
    out.extend(passes_on::effects(ctx, sheet));
    for shred in &sheet.shreds {
        let packets = boost::shred(ctx, shred, rank, Aim::Enemy);
        out.extend(hits::whenever(carried::struck(ctx, kit, sheet.slot), 0.0, packets));
    }
    if let Some(moves) = &sheet.dash {
        out.extend(leap::with_each(ctx, &from, moves, shared::needed(sheet)));
    }
    out.extend(shared::by_attacks(sheet));
    for state in &sheet.states {
        ctx.note(|| LeftOut::new(&from, format!("{:?}", state.kind), Why::Conditional, 0.0));
    }
    out
}

/// What sets a burn off: magic comes from abilities, the rest from attacks; an aura that never
/// ends, from anything.
fn burning(ctx: &Ctx, hit: &Hit) -> combat::Counted {
    let damaging = ctx.who.casts.damaging;
    match hit.timing {
        Timing::Every { .. } => combat::Counted { attacks: true, abilities: damaging },
        _ if hit.kind == HitKind::Magic => combat::Counted { attacks: false, abilities: damaging },
        _ => combat::Counted::ATTACKS,
    }
}

/// Damage, heals and shields that no trigger is given for.
fn untriggered(ctx: &Ctx, kit: &Kit, from: &str, hit: &Hit, rank: u8) -> Option<Effect> {
    // The same heal or damage is often what a mechanic of the champion spells out.
    let spelled =
        kit.mechanics.iter().any(|m| matches!(m, Mechanic::Lifeline { .. } | Mechanic::Drain { slot: None, .. }));
    if hit.kind == HitKind::Shield && !spelled {
        ctx.note(|| LeftOut::new(from, format!("{}: up as the fight starts", hit.source), Why::Guessed, 0.0));
        return Some(Effect::Barrier { amount: hits::amount(ctx, hit, rank), magic_only: hit.magic_only });
    }
    if words::damage(hit.kind).is_some() && of_what_was_dealt(&hit.formula) {
        let share: f64 = hit.formula.terms.iter().filter_map(|term| term.coef.first()).sum();
        return Some(Effect::Rule(Rule::Empower { share, of: Filter::Magic }));
    }
    // A steady heal, or a share of the damage dealt, is a stat: see `permanent`.
    let is_stat = matches!(hit.timing, Timing::Every { .. }) || of_what_was_dealt(&hit.formula);
    if !is_stat && !spelled {
        let size = number(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank));
        ctx.take_asked();
        ctx.note(|| LeftOut::new(from, &hit.source, Why::Conditional, size));
    }
    None
}

/// Bonuses that end, taken as renewed by each ability, and what allies always have.
fn timed(ctx: &Ctx, from: &str, sheet: &Ability, rank: u8) -> Vec<Effect> {
    let mut packets = Vec::new();
    let mut out = Vec::new();
    for raised in &sheet.boosts {
        let named = format!("{:?}", raised.stat);
        if raised.conditional {
            ctx.note(|| LeftOut::new(from, named, Why::Conditional, 0.0));
            continue;
        }
        if let Some(given) = &raised.duration {
            ctx.note(|| LeftOut::new(from, format!("{named}: after each cast"), Why::Guessed, 0.0));
            let lasts = carried::lasts(ctx, sheet, raised, rank, number(ctx, given, rank));
            packets.extend(boost::timed(ctx, from, raised, rank, lasts.max(0.25)));
        } else if raised.ally && !ctx.who.alone {
            let mut each = combat::Bonus::default();
            let amount = number(ctx, &raised.amount, rank);
            if words::boost(raised.stat).is_some_and(|stat| words::stack(&mut each, stat, amount)) {
                out.push(Effect::Aura { each, radius: sheet.width.unwrap_or(0.0) });
            }
        } else if raised.ally {
            ctx.note(|| LeftOut::new(from, named, Why::NoAlly, 0.0));
        } else {
            out.extend(always(ctx, raised.stat, number(ctx, &raised.amount, rank)));
        }
    }
    packets.retain(|p| !matches!(p.aim, Aim::Ally(AllyPick::Strongest)) || !ctx.who.alone);
    let (on, wait, share) = carried::moment(ctx, sheet);
    packets.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), share));
    out.extend(hits::whenever(on, wait, packets));
    out
}

/// What a champion always has and no stat covers.
pub(super) fn always(ctx: &Ctx, stat: BoostStat, amount: f64) -> Option<Effect> {
    let against = |against| Some(Effect::Reduce { share: amount, against });
    match stat {
        BoostStat::DamageReduction => against(Against::All),
        BoostStat::MagicReduction => against(Against::Magic),
        BoostStat::PhysicalReduction => against(Against::Physical),
        BoostStat::Damage => Some(Effect::Amplify { share: amount, when: combat::Condition::Always }),
        BoostStat::FlatReduction | BoostStat::FlatPhysicalReduction => {
            Some(Effect::Rule(Rule::Block { flat: combat::Formula::flat(amount), at_most: guess::MOST_OF_A_HIT }))
        }
        _ if words::lasting(stat).is_some() => None,
        _ => {
            ctx.note(|| LeftOut::new("P", format!("{stat:?}"), Why::NoWord, amount));
            None
        }
    }
}

/// Damage a pressed ability adds to every attack for good: its passive half.
pub(super) fn half(ctx: &Ctx, kit: &Kit, key: &super::Key, way: &hits::Way) -> Vec<Effect> {
    let mine = |hit: &&Hit| super::allies::own_too(ctx, key.sheet, hit);
    let stays = |hit: &&Hit| super::cast::stays(hit, way) && hit.when == When::Always && mine(hit);
    let stays: Vec<&Hit> = key.sheet.hits.iter().filter(stays).collect();
    let mut out = on_attacks(ctx, kit, key.slot, &stays, key.rank);
    for hit in stays {
        out.extend(each_attack(ctx, kit, key.sheet, hit, key.rank));
    }
    out
}

/// What a hit that is not damage gives with each attack. The simulator tells nobody of an ally's
/// attacks: what those bring comes as often as an ordinary champion attacks.
fn each_attack(ctx: &Ctx, kit: &Kit, sheet: &Ability, hit: &Hit, rank: u8) -> Option<Effect> {
    let instant = Hit { timing: Timing::Instant, ..hit.clone() };
    let mut given = hits::aid(ctx, kit, Some(sheet.slot), std::slice::from_ref(&instant), rank);
    heals::after_resistances(sheet, &mut given);
    heals::capped(ctx, sheet, rank, &mut given);
    if sheet.whom(&hit.source) == Whom::OtherAlly {
        return hits::whenever(Event::Every, 1.0 / ordinary().attack_speed, given);
    }
    hits::whenever(Event::Counted(combat::Counted::ATTACKS), 0.0, given)
}
