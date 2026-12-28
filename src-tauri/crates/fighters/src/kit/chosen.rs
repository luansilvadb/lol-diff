//! Two forms to take for good partway through a match, whose keys and passive take the place of
//! the first ones. Which of the two goes with what the champion is building.

use combat::{Effect, Event, Heals, Rule};
use gamedata::kit::{Ability, Factor, Formula, HitKind, Kit, Mechanic, Slot, Stat};

use super::mechanics::{of_what_was_dealt, PASSIVE};
use super::{boost, hits};
use crate::context::Ctx;
use crate::formula::{number, own};
use crate::guess;
use crate::left_out::{LeftOut, Why};

fn forms(kit: &Kit) -> Option<(&str, &str)> {
    kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::ChosenForm { sturdy, deadly } => Some((sturdy.as_str(), deadly.as_str())),
        _ => None,
    })
}

/// Whether `form` is one of the two to take: what one build leaves of it, another one fights.
pub(super) fn to_take(kit: &Kit, form: &str) -> bool {
    forms(kit).is_some_and(|(sturdy, deadly)| form == sturdy || form == deadly)
}

/// The form taken by now.
pub(super) fn form_taken<'a>(ctx: &Ctx, kit: &'a Kit) -> Option<&'a str> {
    let (sturdy, deadly) = forms(kit).filter(|_| ctx.who.minute >= guess::FORM_MINUTE)?;
    let stats = ctx.stats();
    Some(if stats.health - stats.base_health >= guess::STURDY_HEALTH { sturdy } else { deadly })
}

/// The sheet of `slot` in the form taken by now.
fn taken<'a>(ctx: &Ctx, kit: &'a Kit, slot: Slot) -> Option<&'a Ability> {
    let form = form_taken(ctx, kit)?;
    kit.abilities.iter().find(|a| a.slot == slot && a.form.as_deref() == Some(form))
}

/// What the key `sheet` is in the form taken, when that changes it.
pub(super) fn sheet<'a>(ctx: &Ctx, kit: &'a Kit, sheet: &Ability) -> Option<&'a Ability> {
    let taken = taken(ctx, kit, sheet.slot)?;
    let replaced = "nothing a fight can use: the key of the form taken is in its place";
    ctx.note(|| LeftOut::new(format!("{:?}", sheet.slot), replaced, Why::OtherForm, 0.0).for_another_build(true));
    Some(taken)
}

/// What the passive of the form taken gives: healing for what is dealt all along, and its bonuses
/// with an end once, as the fight opens.
pub(super) fn passive(ctx: &Ctx, kit: &Kit) -> Vec<Effect> {
    let now = form_taken(ctx, kit);
    for other in forms(kit).into_iter().flat_map(|(sturdy, deadly)| [sturdy, deadly]).filter(|form| Some(*form) != now)
    {
        let left = || LeftOut::new(PASSIVE, format!("in form {other}"), Why::OtherForm, 0.0);
        ctx.note(|| left().for_another_build(true));
    }
    let Some(sheet) = taken(ctx, kit, Slot::P) else { return Vec::new() };
    // Spell damage alone: what the attacks deal gives nothing back.
    let healing = sheet.hits.iter().filter(|hit| hit.kind == HitKind::Heal && of_what_was_dealt(&hit.formula));
    let share: f64 = healing.map(|hit| dealt_share(ctx, &hit.formula)).sum();
    let heals = (share > 0.0).then_some(Effect::Rule(Rule::Heals(Heals::Abilities { share })));
    let mut packets = Vec::new();
    for raised in sheet.boosts.iter().filter(|raised| !raised.conditional) {
        let seconds = boost::seconds(ctx, raised.duration.as_ref(), 1, guess::WHOLE_FIGHT);
        packets.extend(boost::timed(ctx, "passive", raised, 1, seconds));
    }
    let opening = Event::Cast(ctx.who.casts.own());
    heals.into_iter().chain(hits::whenever(opening, guess::WHOLE_FIGHT, packets)).collect()
}

/// The share of the damage dealt that `formula` gives back.
fn dealt_share(ctx: &Ctx, formula: &Formula) -> f64 {
    let others = |factor: &Factor| match factor {
        Factor::Stat(of) if of.stat != Stat::DamageDealt => own(&ctx.stats(), of),
        Factor::Part(part) => number(ctx, part, 1),
        _ => 1.0,
    };
    let terms = formula.terms.iter();
    terms.map(|term| term.coef.first().copied().unwrap_or(0.0) * term.factors.iter().map(others).product::<f64>()).sum()
}
