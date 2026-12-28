//! Finer corrections of when: how often a hit lands, how long things take, what gives a cooldown
//! back.

use gamedata::kit::{Charges, CooldownRefund, Refund, Refunded, Scope, Stat, State, StateKind, Timing};

use super::adjust::time;
use super::find::Sheet;
use super::fixes::{ability, hits};
use super::piece::{Fix, Name};
use super::tune::{of, times};
use crate::formula::algebra;

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::Instantly(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| h.timing = Timing::Instant),
        Fix::AtAttackSpeed(at, name, seconds) => {
            let seconds = sheet.number(seconds)?;
            let landed = algebra::scale(of(Stat::AttackSpeed, Scope::Total, false), seconds);
            times(sheet, at, name, &landed)?;
            hits(sheet, at, name)?.into_iter().for_each(|h| h.timing = Timing::Over(algebra::constant(seconds)));
        }
        Fix::SideBySide { at, held, each } => {
            let held = sheet.number(held)?.max(1.0);
            let formula = sheet.formula(at, each)?;
            let ranks = algebra::by_rank(&formula).ok_or_else(|| format!("{each} of {at} is not a plain number"))?;
            // Charges come back one after the other; these all at once.
            let recharge = ranks.into_iter().map(|seconds| algebra::round(seconds / held)).collect();
            ability(sheet, at)?.charges = Some(Charges { max: held.min(255.0) as u8, recharge });
        }
        Fix::Over(at, name, seconds) => {
            let seconds = time(sheet, seconds)?;
            hits(sheet, at, name)?.into_iter().for_each(|h| h.timing = Timing::Over(seconds.clone()));
        }
        Fix::StateFor(at, kind, seconds) => {
            let seconds = Some(time(sheet, seconds)?);
            let states = &mut ability(sheet, at)?.states;
            states.retain(|s| s.kind != kind);
            states.push(State { kind, seconds, within: None });
        }
        Fix::OnlyNear { at, within, seconds } => {
            let (seconds, within) = (Some(time(sheet, seconds)?), Some(sheet.number(within)?));
            ability(sheet, at)?.states.push(State { kind: StateKind::Shrouded, seconds, within });
        }
        Fix::NoCast(keys) => {
            for at in keys {
                ability(sheet, at)?.cast_time = 0.0;
            }
        }
        Fix::DefaultCast(keys) => {
            for at in keys {
                ability(sheet, at)?.cast_time = 0.5;
            }
        }
        Fix::Alike(at, first, second) => {
            let timing = hits(sheet, at, first)?.first().map(|h| h.timing.clone()).ok_or("no hit")?;
            hits(sheet, at, second)?.into_iter().for_each(|h| h.timing = timing.clone());
        }
        Fix::CastTime(at, seconds) => {
            let seconds = sheet.number(seconds)?;
            ability(sheet, at)?.cast_time = seconds;
        }
        Fix::CooldownByRank(at, name) => {
            let formula = sheet.formula(at, name)?;
            let ranks = algebra::by_rank(&formula).ok_or_else(|| format!("{name} of {at} is not a plain number"))?;
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| u.what != "cooldown");
            found.cooldown = ranks;
        }
        Fix::AlsoRefund { at, on, what, seconds, share } => {
            let shown = |name: Option<Name>, scale: f64| {
                name.map(|n| sheet.formula(at, n).map(|f| algebra::scale(f, scale))).transpose()
            };
            let refund = Refund { what, seconds: shown(seconds, 1.0)?, share: shown(share, 0.01)? };
            ability(sheet, at)?.refunds.push(CooldownRefund { on, refund });
        }
        Fix::OwnBlow(at) => ability(sheet, at)?.own_blow = true,
        Fix::ComesCounted(at) => ability(sheet, at)?.comes_counted = true,
        Fix::Renewed(at, on) => {
            let refund = Refund { what: Refunded::Itself, seconds: None, share: Some(algebra::constant(1.0)) };
            ability(sheet, at)?.refunds.push(CooldownRefund { on, refund });
        }
        own @ (Fix::Channeled(..)
        | Fix::ChannelsOn(..)
        | Fix::BlowsAtEnd(..)
        | Fix::CastTimeBy(..)
        | Fix::QuickerCast { .. }
        | Fix::BoostWhileCast(..)
        | Fix::LandsAfter(..)
        | Fix::Flight(..)) => super::cast::apply(sheet, own)?,
        other => super::carry::apply(sheet, other)?,
    }
    Ok(())
}
