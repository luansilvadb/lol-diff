//! Corrections of how long things last and how a hit relates to the others of its key.

use gamedata::kit::{
    CooldownRefund, Factor, Formula, Hit, HitKind, Refund, Refunded, Scope, Stat, StatRef, Timing, Trigger, When,
};

use super::adjust::time;
use super::find::{base, Sheet};
use super::fixes::{ability, hits};
use super::piece::{At, Fix, Name};
use crate::formula::algebra;

fn own(stat: Stat) -> Formula {
    algebra::stat(StatRef { stat, scope: Scope::Total, target: false }, vec![1.0])
}

fn first(sheet: &mut Sheet, at: At, name: Name) -> Result<Formula, String> {
    let found = hits(sheet, at, name)?;
    found.first().map(|h| h.formula.clone()).ok_or_else(|| format!("no hit {name} in {at}"))
}

fn new(kind: HitKind, formula: Formula, timing: Timing, source: &str) -> Hit {
    Hit {
        kind,
        formula,
        timing,
        when: When::Always,
        count: 1.0,
        on_hit: false,
        crit: false,
        magic_only: false,
        replaces_attack: false,
        on_attack: false,
        source: source.to_string(),
    }
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::BoostFullAt { at, stat, full } => {
            let full = sheet.number(full)?.max(f64::EPSILON);
            let missing = algebra::scale(own(Stat::MissingHealthFraction), 1.0 / full);
            let reached = algebra::bounded(missing, Vec::new(), vec![1.0]);
            for found in ability(sheet, at)?.boosts.iter_mut().filter(|b| b.stat == stat) {
                found.amount = algebra::mul(std::mem::take(&mut found.amount), reached.clone());
            }
        }
        Fix::AsLongAs(at, kind, hit) => {
            let lasting = hits(sheet, at, hit)?.iter().find_map(|h| match &h.timing {
                Timing::Over(seconds) | Timing::Every { seconds: Some(seconds), .. } => Some(seconds.clone()),
                _ => None,
            });
            let lasting = lasting.ok_or_else(|| format!("{hit} of {at} does not go on"))?;
            let found = ability(sheet, at)?;
            found.controls.iter_mut().filter(|c| c.kind == kind).for_each(|c| c.duration = lasting.clone());
            let what = format!("control {kind:?}");
            found.unresolved.retain(|u| u.what != what);
        }
        Fix::BoostLasts(at, stat, seconds) => {
            let seconds = time(sheet, seconds)?;
            let found = ability(sheet, at)?;
            found.boosts.iter_mut().filter(|b| b.stat == stat).for_each(|b| b.duration = Some(seconds.clone()));
            let what = format!("boost {stat:?}");
            found.unresolved.retain(|u| u.what != what);
        }
        Fix::ShredLasts(at, seconds) => {
            let seconds = sheet.number(seconds)?;
            ability(sheet, at)?.shreds.iter_mut().for_each(|s| s.seconds = seconds);
        }
        Fix::OfOwn(at, stat, of) => {
            for found in ability(sheet, at)?.boosts.iter_mut().filter(|b| b.stat == stat) {
                found.amount = algebra::mul(std::mem::take(&mut found.amount), own(of));
            }
        }
        Fix::OfTarget(at, name) => {
            let factors = hits(sheet, at, name)?.into_iter().flat_map(|h| &mut h.formula.terms);
            for factor in factors.flat_map(|t| &mut t.factors) {
                if let Factor::Stat(of) = factor {
                    of.target |= of.stat == Stat::Health;
                }
            }
        }
        Fix::ResourceIs(at, name, worth) => {
            let worth = sheet.number(worth)?;
            for term in hits(sheet, at, name)?.into_iter().flat_map(|h| &mut h.formula.terms) {
                let before = term.factors.len();
                term.factors.retain(|f| !matches!(f, Factor::Stat(of) if of.stat == Stat::Mana));
                if term.factors.len() < before {
                    term.coef.iter_mut().for_each(|c| *c = algebra::round(*c * worth));
                }
            }
        }
        Fix::AgainByAttack(at, name) => {
            let mut again = hits(sheet, at, name)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            (again.when, again.timing, again.replaces_attack) = (When::Always, Timing::NextAttack, true);
            again.count = 1.0;
            ability(sheet, at)?.hits.push(again);
        }
        Fix::AsKind { at, value, kind, when } => {
            let mut other = hits(sheet, at, value)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            (other.kind, other.when) = (kind, when);
            ability(sheet, at)?.hits.push(other);
        }
        Fix::AddShareOfAttack(at, kind, name) => {
            let share = algebra::scale(sheet.formula(at, name)?, 0.01);
            let mut added = new(kind, algebra::mul(share, own(Stat::AttackDamage)), Timing::PerAttack, name);
            added.crit = true;
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| u.what != "damage" && !u.what.contains(name));
            found.hits.push(added);
        }
        Fix::GivenBack(at, on, seconds) => {
            let seconds = Some(algebra::constant(sheet.number(seconds)?));
            let refund = Refund { what: Refunded::Itself, seconds, share: None };
            ability(sheet, at)?.refunds.push(CooldownRefund { on, refund });
        }
        Fix::GivenBackByCrit { at, plain, critical } => {
            let plain = plain.map(|name| sheet.formula(at, name)).transpose()?.unwrap_or_default();
            let further = algebra::add(sheet.formula(at, critical)?, algebra::scale(plain.clone(), -1.0));
            let seconds = Some(algebra::add(plain, algebra::mul(further, own(Stat::CritChance))));
            let refund = Refund { what: Refunded::Itself, seconds, share: None };
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| !u.what.starts_with("refund "));
            found.refunds.retain(|r| r.on != Trigger::Attack);
            found.refunds.push(CooldownRefund { on: Trigger::Attack, refund });
        }
        Fix::Certain(at, kind) => {
            let controls = &mut ability(sheet, at)?.controls;
            if !controls.iter().any(|c| c.kind == kind) {
                return Err(format!("no {kind:?} in {at}"));
            }
            controls.iter_mut().filter(|c| c.kind == kind).for_each(|c| c.conditional = false);
        }
        Fix::OnlyMore { at, of, over } => {
            let less = algebra::scale(first(sheet, at, over)?, -1.0);
            for found in hits(sheet, at, of)? {
                found.formula = algebra::add(std::mem::take(&mut found.formula), less.clone());
            }
        }
        Fix::OncePerEarlier { at, value, shots } => {
            let shots = sheet.formula(at, shots)?;
            let earlier = algebra::add(shots.clone(), algebra::constant(-1.0));
            let pairs = algebra::scale(algebra::mul(shots, earlier), 0.5);
            for found in hits(sheet, at, value)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), pairs.clone());
            }
            ability(sheet, at)?.unresolved.retain(|u| u.what != "mechanic");
        }
        Fix::HealsDealt(at, percent) => {
            let healed = algebra::scale(own(Stat::DamageDealt), f64::from(percent) / 100.0);
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| u.what != "healing");
            found.hits.push(new(HitKind::Heal, healed, Timing::Instant, "of the damage dealt"));
        }
        Fix::AddOnCrit { at, kind, share } => {
            let struck = algebra::mul(own(Stat::CritChance), own(Stat::CritDamage));
            let whole = algebra::mul(own(Stat::AttackDamage), struck);
            let added = algebra::mul(algebra::scale(sheet.formula(at, share)?, 0.01), whole);
            let found = ability(sheet, at)?;
            found.hits.retain(|h| base(&h.source) != base(share));
            found.unresolved.retain(|u| u.what != "damage" && !u.what.contains(base(share)));
            found.hits.push(new(kind, added, Timing::PerAttack, base(share)));
        }
        other => super::aimed::apply(sheet, other)?,
    }
    Ok(())
}
