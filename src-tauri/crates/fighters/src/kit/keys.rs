//! Which abilities of a sheet are pressed, which only sit there, and which form of each is used.

use gamedata::kit::{Ability, Kit, Mechanic, Slot, Timing, Trigger, When};

use super::{allies, changed, chosen, whom};
use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};

const PRESSED: [Slot; 4] = [Slot::Q, Slot::W, Slot::E, Slot::R];

/// An ability the champion casts, and its place in `Fighter::abilities`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Key<'a> {
    pub slot: Slot,
    pub index: u8,
    pub rank: u8,
    pub sheet: &'a Ability,
    /// The one mechanics of the slot speak of; false for the same key in a second form.
    pub main: bool,
}

/// The abilities cast, and those that work by themselves.
pub(crate) fn split<'a>(ctx: &Ctx, kit: &'a Kit) -> (Vec<Key<'a>>, Vec<&'a Ability>) {
    let mut keys: Vec<Key> = Vec::new();
    let mut passive: Vec<&Ability> = kit.abilities.iter().filter(|a| a.slot == Slot::P && a.form.is_none()).collect();
    for slot in PRESSED {
        let rank = ctx.who.rank(slot);
        for (n, sheet) in chosen(ctx, kit, slot).into_iter().enumerate() {
            if rank == 0 || changed::out_of_form(ctx.who, kit, slot) {
                continue;
            }
            if ctx.who.alone && whom::needs_a_friend(sheet) {
                ctx.note(|| LeftOut::new(format!("{slot:?}"), "a key for an ally", Why::NoAlly, 0.0));
                continue;
            }
            if is_cast(kit, sheet) {
                keys.push(Key { slot, index: keys.len() as u8, rank, sheet, main: n == 0 });
            } else {
                passive.push(sheet);
            }
        }
    }
    (keys, passive)
}

/// The forms of a slot that are used: the first, or every one the champion switches between.
fn chosen<'a>(ctx: &Ctx, kit: &'a Kit, slot: Slot) -> Vec<&'a Ability> {
    let forms = swapped(kit);
    let mut plain = Vec::new();
    let mut second = Vec::new();
    let mut rest = Vec::new();
    for ability in kit.abilities.iter().filter(|a| a.slot == slot) {
        if !works(kit, ability) {
            if ability.form.is_none() && !ability.cooldown.is_empty() {
                ctx.note(|| LeftOut::new(format!("{slot:?}"), "nothing a fight can use", Why::Unresolved, 0.0));
            }
            continue;
        }
        match &ability.form {
            None => plain.push(ability),
            Some(form) if forms.iter().any(|f| *f == form || **f == ability.spell) => second.push(ability),
            Some(_) => rest.push(ability),
        }
    }
    // The keys of the form fought in take the place of the first ones instead of joining them.
    let now = changed::into(ctx.who, kit);
    let of_now = |a: &Ability| a.form.as_ref().is_some_and(|form| now.as_ref().is_some_and(|c| c.forms.contains(form)));
    if let Some(at) = rest.iter().position(|a| of_now(a)) {
        return vec![rest.remove(at)];
    }
    let mut out: Vec<&Ability> = plain.into_iter().take(1).chain(second).collect();
    if out.is_empty() && !rest.is_empty() {
        out.push(rest.remove(0));
    }
    for other in rest {
        let form = other.form.clone().unwrap_or_default();
        if chosen::form_taken(ctx, kit) == Some(form.as_str()) {
            continue;
        }
        let left = || LeftOut::new(format!("{slot:?}"), format!("in form {form}"), Why::OtherForm, 0.0);
        ctx.note(|| left().for_another_build(chosen::to_take(kit, &form)));
    }
    out
}

/// The abilities a key swaps in and out.
fn swapped(kit: &Kit) -> Vec<&String> {
    let forms = |mechanic: &'_ Mechanic| matches!(mechanic, Mechanic::Transform { slot: Some(_), .. });
    kit.mechanics
        .iter()
        .filter(|m| forms(m))
        .flat_map(|m| match m {
            Mechanic::Transform { forms, .. } => forms.iter(),
            _ => [].iter(),
        })
        .collect()
}

fn works(kit: &Kit, ability: &Ability) -> bool {
    let counts = |when: When| matches!(when, When::Always | When::AtBest);
    ability.hits.iter().any(|hit| counts(hit.when))
        || ability.controls.iter().any(|control| !control.conditional)
        || !ability.boosts.is_empty()
        || !ability.states.is_empty()
        || !ability.shreds.is_empty()
        || !ability.refunds.is_empty()
        || ability.dash.is_some()
        || gives_back(kit, ability.slot)
        || allies::rescues(kit, ability)
        || (ability.form.is_none() && (moved_by(kit, ability.slot) || kept_by(kit, ability.slot)))
}

/// Whether all the key does is keep an enemy out of the fight, or alone in it.
fn kept_by(kit: &Kit, of: Slot) -> bool {
    kit.mechanics.iter().any(|mechanic| match mechanic {
        Mechanic::EnemyStasis { slot, .. } | Mechanic::Isolates { slot, .. } => *slot == of,
        _ => false,
    })
}

/// Whether casting it brings another key back.
fn gives_back(kit: &Kit, of: Slot) -> bool {
    kit.abilities.iter().filter(|a| a.slot != of).flat_map(|a| &a.refunds).any(|refund| refund.on == Trigger::Cast(of))
}

/// Whether a mechanic gives the key something of its own to do.
fn moved_by(kit: &Kit, of: Slot) -> bool {
    use Mechanic as M;
    kit.mechanics.iter().any(|mechanic| match mechanic {
        M::Boomerang { slot, .. }
        | M::RapidFire { slot, .. }
        | M::Steal { slot, .. }
        | M::During { slot, .. }
        | M::Weaken { slot, .. }
        | M::KeepsDamage { slot, .. }
        | M::Banks { slot, .. }
        | M::Echo { slot, .. }
        | M::Hijack { slot, .. } => *slot == of,
        M::Proxy { slot, .. } | M::Later { slot, .. } => *slot == of,
        M::Spreads { .. } => super::beside::key_of(mechanic) == Some(of),
        M::Stored { release, .. } => *release == Some(of),
        M::Mark { applied, .. } => applied.contains(&Trigger::Cast(of)),
        M::Transform { slot, boosts, .. } => *slot == Some(of) && !boosts.is_empty(),
        _ => false,
    })
}

/// Whether it is pressed: it has a cooldown or charges, or does something for a time or at once.
/// What is left only adds to attacks and stats.
fn is_cast(kit: &Kit, ability: &Ability) -> bool {
    let waits = ability.cooldown.iter().any(|seconds| *seconds > 0.0) || ability.charges.is_some();
    let timed = ability.boosts.iter().any(|boost| boost.duration.is_some() && !boost.conditional);
    let lands = ability
        .hits
        .iter()
        .any(|hit| hit.when == When::Always && !matches!(hit.timing, Timing::PerAttack | Timing::NextAttack));
    let empowers = ability.empowered.is_some();
    waits || timed || lands || empowers || moved_by(kit, ability.slot)
}
