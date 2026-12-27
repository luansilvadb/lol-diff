//! What a champion gets or the target loses that the reading did not put in the sheet.

use gamedata::kit::{Boost, CooldownRefund, Empowered, Formula, Refund, Scope, Shred, StatRef, State, Timing};

use super::adjust;
use super::find::{base, Sheet};
use super::fixes::{ability, gain, hits};
use super::piece::{At, Fix, Name, Num};
use crate::formula::algebra;

fn optional(sheet: &Sheet, at: At, name: Option<Name>, scale: f64) -> Result<Option<Formula>, String> {
    name.map(|n| sheet.formula(at, n).map(|f| algebra::scale(f, scale))).transpose()
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::Boost(wanted, seconds) => {
            let mut new = gain(sheet, wanted, None)?;
            // A value of the records is kept by rank.
            new.duration = match seconds {
                Some(Num::Of(at, name)) => Some(sheet.formula(at, name)?),
                other => other.map(|n| sheet.number(n)).transpose()?.map(algebra::constant),
            };
            let found = ability(sheet, wanted.at)?;
            found.boosts.retain(|b| b.stat != new.stat || b.amount != new.amount);
            found.unresolved.retain(|u| u.what != format!("boost {:?}", new.stat));
            found.boosts.push(new);
        }
        Fix::Per(at, stat, stacks) => {
            let each = 1.0 / sheet.number(stacks)?.max(1.0);
            let boosts = &mut ability(sheet, at)?.boosts;
            for found in boosts.iter_mut().filter(|b| b.stat == stat) {
                found.amount = algebra::scale(std::mem::take(&mut found.amount), each);
            }
        }
        Fix::ConditionalBoost(at, stat) => {
            let boosts = &mut ability(sheet, at)?.boosts;
            boosts.iter_mut().filter(|b| b.stat == stat).for_each(|b| b.conditional = true);
        }
        Fix::Convert { at, to, from, bonus, share } => {
            let share = sheet.number(share)?;
            let scope = if bonus { Scope::Bonus } else { Scope::Total };
            let amount = algebra::stat(StatRef { stat: from, scope, target: false }, vec![share]);
            let new = Boost { stat: to, amount, duration: None, ally: false, conditional: false };
            ability(sheet, at)?.boosts.push(new);
        }
        Fix::State(at, kind, seconds) => {
            let seconds = seconds.map(|n| sheet.number(n)).transpose()?.map(algebra::constant);
            let states = &mut ability(sheet, at)?.states;
            states.retain(|s| s.kind != kind);
            states.push(State { kind, seconds, within: None });
        }
        Fix::Shred { at, armor, magic_resist, percent, seconds } => {
            let scale = if percent { 0.01 } else { 1.0 };
            let shred = Shred {
                armor: optional(sheet, at, armor, scale)?,
                magic_resist: optional(sheet, at, magic_resist, scale)?,
                percent,
                seconds: sheet.number(seconds)?,
            };
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| !u.what.starts_with("shred "));
            found.shreds = vec![shred];
        }
        Fix::Refund { at, on, what, seconds, share } => {
            // The value may be another ability's: its complaint goes wherever it was.
            for name in seconds.iter().chain(&share) {
                let what = format!("refund {}", base(name));
                sheet.abilities.iter_mut().for_each(|a| a.unresolved.retain(|u| !u.what.starts_with(&what)));
            }
            let seconds = optional(sheet, at, seconds, 1.0)?;
            let share = optional(sheet, at, share, 0.01)?;
            let found = ability(sheet, at)?;
            // The complement's word on what comes back replaces the reading's.
            found.refunds.retain(|r| r.refund.what != what);
            found.refunds.push(CooldownRefund { on, refund: Refund { what, seconds, share } });
        }
        Fix::Empowers(at, attacks, seconds) => {
            let attacks = sheet.number(attacks)?.round() as u8;
            let seconds = seconds.map(|n| sheet.number(n)).transpose()?;
            ability(sheet, at)?.empowered = Some(Empowered { attacks, seconds });
        }
        Fix::TargetCooldown(at, name) => {
            let formula = sheet.formula(at, name)?;
            let ranks = algebra::by_rank(&formula).ok_or_else(|| format!("{name} of {at} is not a plain number"))?;
            ability(sheet, at)?.target_cooldown = ranks;
        }
        Fix::Every(at, name, interval, seconds) => {
            let interval = sheet.number(interval)?;
            let seconds = seconds.map(|n| sheet.number(n)).transpose()?.map(algebra::constant);
            for found in hits(sheet, at, name)? {
                found.timing = Timing::Every { interval, seconds: seconds.clone() };
            }
        }
        other => adjust::apply(sheet, other)?,
    }
    Ok(())
}
