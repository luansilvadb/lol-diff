//! Writes on a key what some of its parts need besides landing.

use gamedata::kit::{Ability, Boost, Circumstance, Depends, Scope, Stat, StatRef, When, SHRED};

use super::find::{base, Sheet};
use super::fixes::{ability, gain};
use super::piece::Fix;
use crate::formula::algebra;

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::HitNeeds(at, name, on) | Fix::HitLacks(at, name, on) => {
            let found = ability(sheet, at)?;
            let named = found.hits.iter().filter(|hit| base(&hit.source) == name && hit.when != When::Total);
            let mut sources: Vec<String> = named.map(|hit| hit.source.clone()).collect();
            sources.dedup();
            if sources.is_empty() {
                return Err(format!("no hit {name} in {at}"));
            }
            sources.into_iter().for_each(|what| add(found, what, on, matches!(fix, Fix::HitLacks(..))));
        }
        Fix::ControlNeeds(at, kind, on) | Fix::ControlLacks(at, kind, on) => {
            let found = ability(sheet, at)?;
            if !found.controls.iter().any(|control| control.kind == kind) {
                return Err(format!("no {kind:?} in {at}"));
            }
            add(found, format!("{kind:?}"), on, matches!(fix, Fix::ControlLacks(..)));
        }
        Fix::StateNeeds(at, kind, on) => {
            let found = ability(sheet, at)?;
            if !found.states.iter().any(|state| state.kind == kind) {
                return Err(format!("no {kind:?} in {at}"));
            }
            add(found, format!("{kind:?}"), on, false);
        }
        Fix::ShredNeeds(at, on) => {
            let found = ability(sheet, at)?;
            if found.shreds.is_empty() {
                return Err(format!("no shred in {at}"));
            }
            add(found, SHRED.to_string(), on, false);
        }
        Fix::RaisesUpTo(wanted) => {
            let best = gain(sheet, wanted, None)?;
            let boosts = &mut ability(sheet, wanted.at)?.boosts;
            let ordinary = boosts.iter().find(|boost| boost.stat == best.stat && !boost.conditional).cloned();
            let ordinary = ordinary.ok_or_else(|| format!("no boost {:?} in {}", best.stat, wanted.at))?;
            boosts.push(Boost { amount: best.amount, conditional: true, ..ordinary });
        }
        Fix::BoostByCrit(at, stat) => {
            let chance = StatRef { stat: Stat::CritChance, scope: Scope::Total, target: false };
            for found in ability(sheet, at)?.boosts.iter_mut().filter(|boost| boost.stat == stat) {
                found.amount = algebra::mul(std::mem::take(&mut found.amount), algebra::stat(chance, vec![1.0]));
            }
        }
        Fix::BoostNeeds(at, stat, on) => {
            let found = ability(sheet, at)?;
            if !found.boosts.iter().any(|boost| boost.stat == stat) {
                return Err(format!("no boost {stat:?} in {at}"));
            }
            add(found, format!("{stat:?}"), on, false);
        }
        other => super::add::apply(sheet, other)?,
    }
    Ok(())
}

fn add(to: &mut Ability, what: String, on: Circumstance, unless: bool) {
    let new = Depends { what, on, unless };
    if !to.depends.contains(&new) {
        to.depends.push(new);
    }
}
