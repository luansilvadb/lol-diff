//! Hits a key borrows from another or deals as two kinds, and keys that answer to the damage taken,
//! to their own pace or to the champion's form.

use gamedata::kit::{CooldownRefund, Mechanic, Refund, Refunded, Scope, Slot, Stat, StatRef, Timing, When};

use super::find::{base, Sheet};
use super::fixes::{ability, hits};
use super::parts::many;
use super::piece::{Fix, Piece};
use super::tune::by_level;
use super::whose::{quoted, ranked};
use crate::formula::algebra;

fn own(stat: Stat) -> gamedata::kit::Formula {
    algebra::stat(StatRef { stat, scope: Scope::Total, target: false }, vec![1.0])
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        // Applied to the attack, which is no ability: see `aimed`.
        Fix::Shoots(_) => {}
        Fix::SplitKind { at, value, share, kind } => {
            let share = sheet.number(share)?;
            let mut split = Vec::new();
            for found in hits(sheet, at, value)? {
                let mut other = found.clone();
                (other.kind, other.formula) = (kind, algebra::scale(other.formula, share));
                found.formula = algebra::scale(std::mem::take(&mut found.formula), 1.0 - share);
                split.push(other);
            }
            ability(sheet, at)?.hits.extend(split);
        }
        Fix::AddPartOf { at, of, share, count, kind } => {
            let mut new = sheet.hits(of)?.into_iter().next().ok_or("no hit")?;
            if let Some(share) = share {
                let part = sheet.formula(at, share)?;
                // Two keys' ranks in one figure would both be read at one of them: the ultimate's
                // are set by champion level, so it is written by level and the other's rank is left.
                let another = quoted(&sheet.records, share).is_some_and(|slot| slot != Slot::R);
                let two = another && ranked(&part) && ability(sheet, of.0)?.slot == Slot::R;
                if two {
                    new.formula = by_level(new.formula);
                }
                new.formula = algebra::mul(new.formula, part);
                new.source = if two { share } else { base(share) }.to_string();
            }
            (new.count, new.when, new.on_hit) = (sheet.number(count)?, When::Always, false);
            new.kind = kind.unwrap_or(new.kind);
            // On its own ability it lands as the whole does; on another, with the key.
            if of.0 != at {
                new.timing = Timing::Instant;
            }
            ability(sheet, at)?.hits.push(new);
        }
        Fix::PlusCritAttack(at, name) => {
            let past_one = algebra::add(own(Stat::CritDamage), algebra::constant(-1.0));
            let grown = algebra::add(algebra::constant(1.0), algebra::mul(own(Stat::CritChance), past_one));
            let attack = algebra::mul(own(Stat::AttackDamage), grown);
            for found in hits(sheet, at, name)? {
                found.formula = algebra::add(std::mem::take(&mut found.formula), attack.clone());
                found.crit = true;
            }
        }
        Fix::WrittenRefund { at, on, percent } => {
            let share = Some(algebra::constant(f64::from(percent) / 100.0));
            let refund = Refund { what: Refunded::Itself, seconds: None, share };
            ability(sheet, at)?.refunds.push(CooldownRefund { on, refund });
        }
        Fix::Endless(at, name) => {
            let formula = sheet.formula(at, name)?;
            let ranks = algebra::by_rank(&formula).ok_or_else(|| format!("{name} of {at} is not a plain number"))?;
            let first = ranks.first().copied().unwrap_or_default();
            let found = ability(sheet, at)?;
            for hit in &mut found.hits {
                if let Timing::Every { seconds, .. } = &mut hit.timing {
                    *seconds = Some(algebra::constant(first));
                }
            }
            let own = |i: usize| found.cooldown.get(i).or(found.cooldown.last()).copied().unwrap_or_default();
            let waits = ranks.iter().enumerate().map(|(i, long)| if *long > 10.0 * first { 0.0 } else { own(i) });
            found.cooldown = algebra::collapse(waits.collect());
        }
        Fix::Points(at, ranks) => ability(sheet, at)?.ranks = ranks,
        Fix::DropRefunds(at) => ability(sheet, at)?.refunds.clear(),
        own @ (Fix::AimedAs(..)
        | Fix::Reaches(..)
        | Fix::Speed(..)
        | Fix::ChargesTo(..)
        | Fix::Ground(..)
        | Fix::LandsOn(..)
        | Fix::AddShareOf { .. }
        | Fix::SureCrit { .. }
        | Fix::SureCritShot { .. }
        | Fix::OwnPace(..)
        | Fix::Variant(..)
        | Fix::NoCrit(..)
        | Fix::HitFromLevel(..)
        | Fix::ReachByLevel(..)
        | Fix::RechargeByRank(..)) => super::aimed::apply(sheet, own)?,
        other => super::refine::apply(sheet, other)?,
    }
    Ok(())
}

// What the reading left open on that key is what the piece now says.
fn explained(sheet: &mut Sheet, slot: Slot, what: &[&str]) {
    for ability in sheet.abilities.iter_mut().filter(|a| a.slot == slot && a.form.is_none()) {
        ability.unresolved.retain(|u| !what.iter().any(|start| u.what.starts_with(start)));
    }
}

pub fn build(sheet: &mut Sheet, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::GivesBack { slot, seconds, first, first_seconds, share, most, missed } => {
            explained(sheet, slot, &["heal", "Heal"]);
            Mechanic::GivesBack {
                slot,
                seconds: sheet.number(seconds)?,
                first: sheet.formula(first.0, first.1)?,
                first_seconds: sheet.number(first_seconds)?,
                share: sheet.formula(share.0, share.1)?,
                most: most.map(|most| sheet.formula(most.0, most.1)).transpose()?,
                missed: missed.map(|missed| sheet.formula(missed.0, missed.1)).transpose()?,
            }
        }
        Piece::Shrugs { cooldown } => Mechanic::Shrugs { cooldown: sheet.formula(cooldown.0, cooldown.1)? },
        Piece::Pierces { slot, armor } => {
            Mechanic::Pierces { slot, armor: algebra::scale(sheet.formula(armor.0, armor.1)?, 0.01) }
        }
        Piece::Ramps { slot, max, seconds, sooner, stronger } => {
            explained(sheet, slot, &["mechanic"]);
            Mechanic::Ramps {
                slot,
                max: many(sheet, Some(max))?.unwrap_or(1),
                seconds: sheet.number(seconds)?,
                sooner: sheet.formula(sooner.0, sooner.1)?,
                stronger: algebra::scale(sheet.formula(stronger.0, stronger.1)?, 0.01),
            }
        }
        Piece::NeedsForm { slot } => Mechanic::NeedsForm { slot },
        other => return Err(format!("{other:?} is built elsewhere")),
    })
}
