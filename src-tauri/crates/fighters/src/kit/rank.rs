//! Whose rank the figures of a mechanic follow, when it does not say.

use std::borrow::Cow;

use gamedata::kit::{Ability, Boost, Formula, Hit, Kit, Mechanic, Slot, Trigger, When};

use crate::context::Who;

const BASIC: [Slot; 3] = [Slot::Q, Slot::W, Slot::E];

/// The rank to read `mechanic` at; 0 when the key it hangs on has not been learned.
pub(super) fn of(who: &Who, kit: &Kit, mechanic: &Mechanic) -> u8 {
    let listed = listed(mechanic);
    match named(mechanic) {
        // A passive has one rank: figures it lists by rank are another key's, and it is there
        // before that one is learned.
        Some(Slot::P) if listed > 1 => who.rank(likely(kit, listed)).max(1),
        Some(slot) => who.rank(slot),
        None if listed <= 1 => 1,
        None => who.rank(likely(kit, listed)),
    }
}

/// The rank to read a hit at, where what deals it has `rank`.
pub(super) fn of_hit(who: &Who, hit: &Hit, rank: u8) -> u8 {
    hit.ranks_of.map_or(rank, |slot| who.rank(slot).max(1))
}

/// The sheet as far as it reaches at `rank`: a dash or a held reach that goes as far as it does
/// at rank 1 goes with it.
pub(super) fn reaching(sheet: &Ability, rank: u8) -> Cow<'_, Ability> {
    let held = &sheet.range_by_rank;
    let far = held.get(usize::from(rank.max(1)) - 1).or(held.last());
    let (Some(&first), Some(&far)) = (held.first(), far) else {
        return Cow::Borrowed(sheet);
    };
    let mut out = sheet.clone();
    let grown = |near: &mut Option<f64>| {
        if *near == Some(first) {
            *near = Some(far);
        }
    };
    grown(&mut out.range);
    out.dash.iter_mut().for_each(|dash| grown(&mut dash.distance));
    out.charge.iter_mut().for_each(|charge| grown(&mut charge.reach));
    // Said once: what is asked again is already at its rank.
    out.range_by_rank.clear();
    Cow::Owned(out)
}

/// The key the mechanic itself speaks of.
fn named(mechanic: &Mechanic) -> Option<Slot> {
    use Mechanic as M;
    let single = |triggers: &[Trigger]| match triggers {
        [Trigger::Cast(slot) | Trigger::Hit(slot)] => Some(*slot),
        _ => None,
    };
    match mechanic {
        M::Boomerang { slot, .. }
        | M::Recast { slot, .. }
        | M::RapidFire { slot, .. }
        | M::Execute { slot, .. }
        | M::ExecuteUnder { slot, .. }
        | M::Proxy { slot, .. }
        | M::WhileReady { slot, .. }
        | M::Later { slot, .. }
        | M::KeepsMore { slot, .. }
        | M::Awakens { slot, .. }
        | M::CostGrows { slot, .. }
        | M::Restores { slot, .. }
        | M::SwapsAttack { slot, .. }
        | M::Steal { slot, .. } => Some(*slot),
        // What a key repeats, or does while another lasts, is as strong as that key is.
        M::Echo { slot, copied, .. } => Some(copied.first().copied().unwrap_or(*slot)),
        M::During { slot, on, .. } => Some(single(on).unwrap_or(*slot)),
        M::Stored { release: Some(slot), counted, .. } if !counted.contains(&Trigger::Cast(*slot)) => Some(*slot),
        M::Transform { slot, .. } | M::Milestone { slot, .. } | M::Drain { slot, .. } => *slot,
        M::KeyHaste { by, .. } => Some(*by),
        M::Mark { applied, .. } => single(applied),
        M::EveryNth { counted, .. } | M::OnCooldown { counted, .. } => single(counted),
        M::Spreads { on, .. } | M::OnLone { on, .. } => single(on),
        M::Counter { per, .. } => single(per),
        _ => None,
    }
}

/// The rank to read the share a cooldown loses at, while `lasts` does: that of the key that waits
/// less, unless only the other has as many ranks as there are figures.
pub(super) fn shorter(who: &Who, kit: &Kit, less: &Formula, (waits, lasts): (Slot, Slot)) -> u8 {
    let figures = less.terms.iter().map(|term| term.coef.len()).max().unwrap_or(0);
    let has = |slot| kit.abilities.iter().any(|a| a.slot == slot && usize::from(a.ranks) == figures);
    let slot = if has(lasts) && !has(waits) { lasts } else { waits };
    who.rank(slot).max(1)
}

/// Three figures are an ultimate's. More are a basic ability's: the one that is not cast, or else
/// the one whose own sheet deals nothing, as a passive that hits does it elsewhere.
fn likely(kit: &Kit, listed: usize) -> Slot {
    if listed == 3 {
        return Slot::R;
    }
    let sheets = |slot: Slot| kit.abilities.iter().find(move |a| a.slot == slot && a.form.is_none());
    let no_cooldown = |slot: &Slot| sheets(*slot).is_some_and(|a| a.cooldown.iter().all(|s| *s <= 0.0));
    let deals_nothing = |slot: &Slot| {
        sheets(*slot)
            .is_some_and(|a| a.hits.iter().all(|h| h.when != When::Always || h.kind.eq(&gamedata::kit::HitKind::Heal)))
    };
    let first = |wanted: &dyn Fn(&Slot) -> bool| BASIC.into_iter().find(|slot| wanted(slot));
    first(&no_cooldown).or_else(|| first(&deals_nothing)).unwrap_or(Slot::W)
}

/// The most ranks any of its figures is given for.
fn listed(mechanic: &Mechanic) -> usize {
    use Mechanic as M;
    let formula = |f: &Formula| f.terms.iter().map(|term| term.coef.len()).max().unwrap_or(0);
    let hits = |hits: &[Hit]| hits.iter().map(|hit| formula(&hit.formula)).max().unwrap_or(0);
    let boosts = |boosts: &[Boost]| boosts.iter().map(|b| formula(&b.amount)).max().unwrap_or(0);
    match mechanic {
        M::EveryNth { hits: h, per_stack, boosts: b, .. } => hits(h).max(hits(per_stack)).max(boosts(b)),
        M::Stored { while_held, first, each, at_max, .. } => {
            hits(while_held).max(hits(first)).max(hits(each)).max(boosts(at_max))
        }
        M::AfterCast { hits: h, .. }
        | M::Mark { hits: h, .. }
        | M::Recast { hits: h, .. }
        | M::Proxy { hits: h, .. }
        | M::Echo { hits: h, .. }
        | M::AttackIs { hits: h }
        | M::WhileReady { hits: h, .. }
        | M::AtMaxStacks { hits: h, .. }
        | M::Primed { hits: h, .. }
        | M::Spreads { hits: h, .. }
        | M::OnLone { hits: h, .. }
        | M::Building { hits: h, .. }
        | M::Magazine { last: h, .. } => hits(h),
        M::OnCooldown { hits: h, cooldown, .. }
        | M::EachOnCooldown { hits: h, cooldown, .. }
        | M::Lifeline { hits: h, cooldown, .. } => hits(h).max(formula(cooldown)),
        M::BuildsUp { least, most, .. } => hits(least).max(hits(most)),
        M::Stacking { boosts: b, .. } | M::Counter { boosts: b, .. } => boosts(b),
        M::During { hits: h, boosts: b, .. } | M::InForm { hits: h, boosts: b, .. } => hits(h).max(boosts(b)),
        M::KeyHaste { amount, .. } => formula(amount),
        M::SwapsAttack { range, hits: h, boosts: b, .. } => formula(range).max(hits(h)).max(boosts(b)),
        M::Drain { share, .. } | M::DealtAgain { share, .. } => formula(share),
        M::ExecuteUnder { health, .. } | M::Revive { health, .. } => formula(health),
        _ => 0,
    }
}
