//! Split compound damage where critical strikes affect only part of a formula.

use gamedata::kit::{Factor, Formula, Scope, Stat, StatRef, Term};

use super::find::{base, Sheet};
use super::fix::CritPart;
use super::fixes::ability;
use super::values::{At, Name};
use crate::formula::algebra;

pub fn split(sheet: &mut Sheet, at: At, name: Name, part: CritPart) -> Result<(), String> {
    let ability = ability(sheet, at)?;
    if matches!(part, CritPart::BaseAttack | CritPart::BaseAttackWithExtra(_)) {
        let mut changed = 0;
        for hit in ability.hits.iter_mut().filter(|hit| base(&hit.source) == name) {
            if !hit.replaces_attack {
                return Err(format!("{name} in {at} is not an empowered attack"));
            }
            if !hit.formula.min.is_empty() || !hit.formula.max.is_empty() {
                return Err(format!("cannot split bounded hit {name} in {at}"));
            }
            let has_attack = hit.formula.terms.iter().any(|term| {
                term.factors.len() == 1
                    && term.coef.first().is_some_and(|coefficient| *coefficient >= 1.0)
                    && matches!(term.factors.first(), Some(Factor::Stat(stat)) if stat.stat == Stat::AttackDamage && stat.scope == Scope::Total)
            });
            if !has_attack {
                return Err(format!("{name} in {at} has no whole attack damage"));
            }
            let attack = algebra::stat(
                StatRef { stat: Stat::AttackDamage, scope: Scope::Total, target: false },
                vec![1.0],
            );
            let mut bonus = algebra::add(std::mem::take(&mut hit.formula), algebra::scale(attack.clone(), -1.0));
            if let CritPart::BaseAttackWithExtra(extra) = part {
                let chance = algebra::stat(
                    StatRef { stat: Stat::CritChance, scope: Scope::Total, target: false },
                    vec![extra],
                );
                bonus = algebra::add(bonus, algebra::mul(attack, chance));
            }
            hit.formula = bonus;
            hit.crit = false;
            hit.replaces_attack = false;
            changed += 1;
        }
        return if changed > 0 { Ok(()) } else { Err(format!("no hit {name} in {at}")) };
    }
    let mut changed = Vec::new();
    let mut plain = Vec::new();
    for (index, hit) in ability.hits.iter().enumerate().filter(|(_, hit)| base(&hit.source) == name) {
        if !hit.formula.min.is_empty() || !hit.formula.max.is_empty() {
            return Err(format!("cannot split bounded hit {name} in {at}"));
        }
        let (critical, other): (Vec<Term>, Vec<Term>) = hit
            .formula
            .terms
            .iter()
            .cloned()
            .partition(|term| critical_term(term, part));
        if critical.is_empty() || other.is_empty() {
            return Err(format!("{name} in {at} has no two critical parts"));
        }
        let mut crit_hit = hit.clone();
        crit_hit.formula = Formula { terms: critical, ..Formula::default() };
        crit_hit.crit = true;
        let mut plain_hit = hit.clone();
        plain_hit.formula = Formula { terms: other, ..Formula::default() };
        plain_hit.crit = false;
        plain_hit.on_hit = false;
        plain_hit.on_attack = false;
        plain_hit.replaces_attack = false;
        changed.push((index, crit_hit));
        plain.push(plain_hit);
    }
    if changed.is_empty() {
        return Err(format!("no hit {name} in {at}"));
    }
    for (index, hit) in changed {
        ability.hits[index] = hit;
    }
    ability.hits.extend(plain);
    Ok(())
}

fn critical_term(term: &Term, part: CritPart) -> bool {
    match part {
        CritPart::AttackDamage => term
            .factors
            .iter()
            .any(|factor| matches!(factor, Factor::Stat(stat) if stat.stat == Stat::AttackDamage)),
        CritPart::ExceptStacks => !term.factors.iter().any(|factor| matches!(factor, Factor::Stacks(_))),
        CritPart::BaseAttack | CritPart::BaseAttackWithExtra(_) => false,
    }
}
