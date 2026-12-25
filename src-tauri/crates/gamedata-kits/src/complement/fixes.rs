//! Corrections of what the automatic reading got wrong for one champion.

use gamedata::kit::{Ability, Boost, Control, Factor, Hit, Stat, Timing, When};

use super::add;
use super::find::{base, Sheet};
use super::piece::{At, Fix, Gain, Name, Take};
use crate::formula::algebra;

pub fn ability<'a>(sheet: &'a mut Sheet, at: At) -> Result<&'a mut Ability, String> {
    let index = sheet.index(at)?;
    sheet.abilities.get_mut(index).ok_or_else(|| format!("no ability {at}"))
}

pub fn hits<'a>(sheet: &'a mut Sheet, at: At, name: Name) -> Result<Vec<&'a mut Hit>, String> {
    let found: Vec<&mut Hit> = ability(sheet, at)?.hits.iter_mut().filter(|h| base(&h.source) == name).collect();
    if found.is_empty() {
        return Err(format!("no hit {name} in {at}"));
    }
    Ok(found)
}

/// The bonus a gain names, in the unit its stat takes.
pub fn gain(sheet: &Sheet, gain: Gain, duration: Option<f64>) -> Result<Boost, String> {
    use gamedata::kit::BoostStat::*;
    let mut amount = sheet.formula(gain.at, gain.value)?;
    if let Some(less) = gain.less {
        amount = algebra::add(amount, algebra::scale(sheet.formula(gain.at, less)?, -1.0));
    }
    let shown_in_percent = matches!(
        gain.stat,
        AttackSpeed
            | MoveSpeed
            | DamageReduction
            | CritChance
            | CritDamage
            | ArmorPenPercent
            | MagicPenPercent
            | LifeSteal
            | Omnivamp
            | Tenacity
            | SlowResist
            | HealingReceived
            | MagicReduction
            | PhysicalReduction
    );
    if shown_in_percent {
        amount = algebra::scale(amount, 0.01);
    }
    let duration = duration.map(algebra::constant);
    Ok(Boost { stat: gain.stat, amount, duration, ally: false, conditional: false })
}

fn give(sheet: &mut Sheet, take: Take, to: At) -> Result<(), String> {
    let mut found = sheet.hits(take)?;
    sheet.remove(take);
    let ability = ability(sheet, to)?;
    // The target may already have read the same number through its own tooltip.
    found.retain(|new| !ability.hits.iter().any(|h| h.kind == new.kind && h.formula == new.formula));
    ability.hits.extend(found);
    ability.unresolved.retain(|u| u.what != "damage");
    Ok(())
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::When(at, name, when) => hits(sheet, at, name)?.into_iter().for_each(|h| h.when = when),
        Fix::PerAttack(at, name) => {
            hits(sheet, at, name)?.into_iter().for_each(|h| (h.timing, h.when) = (Timing::PerAttack, When::Always))
        }
        Fix::ReplacesAttack(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| {
            (h.when, h.replaces_attack) = (When::Always, true);
            if h.timing == Timing::Instant {
                h.timing = Timing::NextAttack;
            }
        }),
        Fix::Count(at, name, count) => {
            let count = sheet.number(count)?;
            hits(sheet, at, name)?.into_iter().for_each(|h| h.count = count);
        }
        Fix::Again(at, name) => {
            let mut again = hits(sheet, at, name)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            again.count = 1.0;
            ability(sheet, at)?.hits.push(again);
        }
        Fix::Single(at, name) => {
            hits(sheet, at, name)?;
            let mut seen = false;
            ability(sheet, at)?.hits.retain(|h| base(&h.source) != name || !std::mem::replace(&mut seen, true));
        }
        // Gone whether it was read as a hit or left unread as a share of something.
        Fix::Drop(at, name) => {
            let found = ability(sheet, at)?;
            let unread = found.unresolved.len();
            found.unresolved.retain(|u| !u.what.split_once(' ').is_some_and(|(_, source)| base(source) == name));
            if found.unresolved.len() == unread {
                hits(sheet, at, name)?;
            }
            sheet.remove(Take(at, name));
        }
        Fix::DropBoosts(at) => ability(sheet, at)?.boosts.clear(),
        Fix::DropBoost(at, stat) => ability(sheet, at)?.boosts.retain(|b| b.stat != stat),
        Fix::Grant(wanted) => {
            let boost = gain(sheet, wanted, None)?;
            ability(sheet, wanted.at)?.boosts.push(boost);
        }
        Fix::DropControl(at, kind) => {
            let found = ability(sheet, at)?;
            found.controls.retain(|c| c.kind != kind);
            let what = format!("control {kind:?}");
            found.unresolved.retain(|u| !u.what.starts_with(&what));
        }
        Fix::AddControl(at, kind, seconds) => {
            let duration = algebra::constant(sheet.number(seconds)?);
            let new = Control { kind, duration, longest: None, strength: None, conditional: false };
            ability(sheet, at)?.controls.push(new);
        }
        Fix::Conditional(at, kind) => {
            let controls = &mut ability(sheet, at)?.controls;
            controls.iter_mut().filter(|c| c.kind == kind).for_each(|c| c.conditional = true);
        }
        Fix::Lasts(at, kind, seconds) => {
            let seconds = algebra::constant(sheet.number(seconds)?);
            let found = ability(sheet, at)?;
            found.controls.iter_mut().filter(|c| c.kind == kind).for_each(|c| c.duration = seconds.clone());
            let what = format!("control {kind:?}");
            found.unresolved.retain(|u| u.what != what);
        }
        Fix::Cooldown(at, name) => {
            let formula = sheet.formula(at, name)?;
            let found = ability(sheet, at)?;
            // These fall with the champion level until 13: the ranks are spread over that span, so
            // that the last one is the real floor.
            let levels = (0..found.ranks).map(|rank| 1 + 3 * rank);
            // The value before any haste.
            let unhasted = |f: &Factor| match f {
                Factor::Stat(s) if s.stat == Stat::CooldownMultiplier => 1.0,
                _ => 0.0,
            };
            let values = levels.map(|level| formula.value(1, level, &unhasted)).collect();
            found.cooldown = algebra::collapse(values);
        }
        Fix::Give(take, to) => give(sheet, take, to)?,
        // Forms are read before the fixes, with the other abilities.
        Fix::Form(..) => {}
        other => add::apply(sheet, other)?,
    }
    Ok(())
}
