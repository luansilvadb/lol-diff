//! A second form no key brings: it comes from fighting, lasts a while and has keys of its own.
//!
//! The simulator has one set of keys for each fighter, so the form is settled before the fight. A
//! fight of many is what the champion saves it for, and is over before the form is; whoever comes
//! alone starts in the first one.

use gamedata::kit::{Kit, Mechanic, Slot, Trigger};

use crate::context::Who;

pub(crate) struct Changed<'a> {
    pub forms: &'a [String],
    /// Added to the reach of the attacks.
    pub attack_range: f64,
}

/// The second form, when the sheet has one with keys that comes by itself and goes again.
fn second(kit: &Kit) -> Option<Changed<'_>> {
    kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Transform { slot: None, forms, seconds: Some(_), attack_range, .. } if !forms.is_empty() => {
            Some(Changed { forms, attack_range: attack_range.unwrap_or(0.0) })
        }
        _ => None,
    })
}

/// The form fought in, when it is not the first.
pub(crate) fn into<'a>(who: &Who, kit: &'a Kit) -> Option<Changed<'a>> {
    second(kit).filter(|_| !who.alone)
}

/// Whether `slot` swaps the champion between two forms that each have keys worth going back for.
pub(super) fn swaps(kit: &Kit, slot: Slot) -> bool {
    let others = |forms: &[String]| {
        kit.abilities.iter().any(|a| a.slot != slot && a.form.as_ref().is_some_and(|form| forms.contains(form)))
    };
    kit.mechanics.iter().any(|m| match m {
        Mechanic::Transform { slot: Some(of), forms, seconds: None, .. } => *of == slot && others(forms),
        _ => false,
    })
}

/// The share of a fight that what only one form has is there: half, for one that goes from a form to
/// the other to use the keys of both.
pub(super) fn share(kit: &Kit) -> f64 {
    if [Slot::Q, Slot::W, Slot::E, Slot::R].into_iter().any(|slot| swaps(kit, slot)) {
        0.5
    } else {
        1.0
    }
}

/// Whether `slot` only works in the form the champion is not in.
pub(super) fn out_of_form(who: &Who, kit: &Kit, slot: Slot) -> bool {
    let wants = |m: &Mechanic| matches!(m, Mechanic::NeedsForm { slot: of } if *of == slot);
    kit.mechanics.iter().any(wants) && second(kit).is_some() && into(who, kit).is_none()
}

/// Whether a mechanic counts the hits of keys the champion left behind with its first form.
pub(super) fn left_behind(who: &Who, kit: &Kit, mechanic: &Mechanic) -> bool {
    let Some(now) = into(who, kit) else { return false };
    let swapped = |slot: Slot| {
        let of_the_form = |a: &&gamedata::kit::Ability| a.form.as_ref().is_some_and(|form| now.forms.contains(form));
        kit.abilities.iter().filter(of_the_form).any(|a| a.slot == slot)
    };
    let Mechanic::EveryNth { counted, .. } = mechanic else { return false };
    counted.iter().any(|on| matches!(on, Trigger::Hit(slot) | Trigger::Cast(slot) if swapped(*slot)))
}
