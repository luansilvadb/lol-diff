//! Hits the automatic reading does not put on an ability, built from the game's values.

use gamedata::kit::{Hit, HitKind, Stat, StatRef, Timing, When};

use super::find::{base, Sheet};
use super::fixes::{ability, hits};
use super::grants;
use super::piece::{At, Fix, Name};
use crate::formula::algebra;

pub fn hit(kind: HitKind, formula: gamedata::kit::Formula, name: Name, when: When, timing: Timing) -> Hit {
    let source = name.to_string();
    Hit {
        kind,
        formula,
        timing,
        when,
        count: 1.0,
        on_hit: false,
        crit: false,
        magic_only: false,
        below: None,
        seconds: None,
        replaces_attack: false,
        on_attack: false,
        source,
        ranks_of: None,
    }
}

// What was said to be missing is here now.
fn added(sheet: &mut Sheet, at: At, name: Name, new: Hit) -> Result<(), String> {
    let found = ability(sheet, at)?;
    found.unresolved.retain(|u| u.what != "damage" && !u.what.contains(name));
    found.hits.push(new);
    Ok(())
}

fn attack_damage() -> gamedata::kit::Formula {
    let total = StatRef { stat: Stat::AttackDamage, scope: Default::default(), target: false };
    algebra::stat(total, vec![1.0])
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::Add(at, kind, name, when) => {
            let new = hit(kind, sheet.formula(at, name)?, name, when, Timing::Instant);
            // The reading may have found the same value under another kind or standing.
            ability(sheet, at)?.hits.retain(|h| base(&h.source) != base(name));
            added(sheet, at, base(name), new)
        }
        Fix::AddPerStack(at, kind, name, times) => {
            let mut formula = sheet.formula(at, name)?;
            if let Some(times) = times {
                formula = algebra::mul(formula, sheet.formula(at, times)?);
            }
            added(sheet, at, name, hit(kind, formula, name, When::Always, Timing::PerStack))
        }
        Fix::AddWeaker { at, kind, value, share, count } => {
            let formula = algebra::mul(sheet.formula(at, value)?, sheet.formula(at, share)?);
            let mut new = hit(kind, formula, share, When::Always, Timing::Instant);
            new.count = f64::from(count);
            added(sheet, at, value, new)
        }
        Fix::AddShareOfDealt(at, kind, name) => {
            let dealt = StatRef { stat: Stat::DamageDealt, scope: Default::default(), target: false };
            let formula = algebra::mul(sheet.formula(at, name)?, algebra::stat(dealt, vec![1.0]));
            added(sheet, at, name, hit(kind, formula, name, When::Always, Timing::Instant))
        }
        Fix::AttackShare(at, name) => {
            // The game shows the multiplier in percent.
            let share = algebra::scale(sheet.formula(at, name)?, 0.01);
            let mut new =
                hit(HitKind::Physical, algebra::mul(share, attack_damage()), name, When::Always, Timing::PerAttack);
            (new.replaces_attack, new.crit) = (true, true);
            ability(sheet, at)?.hits.retain(|h| base(&h.source) != name);
            added(sheet, at, name, new)
        }
        Fix::PlusAttack(at, name) => {
            for found in hits(sheet, at, name)? {
                found.formula = algebra::add(std::mem::take(&mut found.formula), attack_damage());
            }
            Ok(())
        }
        Fix::Ramped { at, value, step, more } => {
            let first = hits(sheet, at, value)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            let step = step.map(|name| sheet.formula(at, name)).transpose()?;
            let further = (1..=more).map(|cast| {
                let mut next = first.clone();
                if let Some(step) = &step {
                    let grown = algebra::add(algebra::constant(1.0), algebra::scale(step.clone(), f64::from(cast)));
                    next.formula = algebra::mul(next.formula, grown);
                }
                next
            });
            let further: Vec<Hit> = further.collect();
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| u.what != "mechanic");
            found.hits.extend(further);
            Ok(())
        }
        Fix::Times(at, name, times) => {
            let times = sheet.formula(at, times)?;
            for found in hits(sheet, at, name)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), times.clone());
            }
            ability(sheet, at)?.unresolved.retain(|u| u.what != "mechanic");
            Ok(())
        }
        Fix::Drain(at, name) => {
            let mut healed = hits(sheet, at, name)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            healed.kind = HitKind::Heal;
            ability(sheet, at)?.hits.push(healed);
            Ok(())
        }
        Fix::PartAtOnce(at, name, share) => {
            let share = sheet.number(share)?;
            let mut upfront = Vec::new();
            for found in hits(sheet, at, name)? {
                let mut first = found.clone();
                first.formula = algebra::scale(first.formula, share);
                first.timing = Timing::Instant;
                upfront.push(first);
                found.formula = algebra::scale(std::mem::take(&mut found.formula), 1.0 - share);
            }
            ability(sheet, at)?.hits.extend(upfront);
            Ok(())
        }
        other => grants::apply(sheet, other),
    }
}
