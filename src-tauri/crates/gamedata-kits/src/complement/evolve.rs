//! Pieces about a key that works otherwise for a while, or once the champion has grown enough.

use gamedata::kit::{CooldownRefund, Mechanic, Refund, Refunded, Scope, StatRef, State, Trigger};

use super::adjust::time;
use super::find::Sheet;
use super::parts::{count, Taken};
use super::piece::{Num, Piece};
use super::unlocks::standing;
use crate::formula::algebra;

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Evolves { slot, stat, bonus, at, hits, states, refund, marks } => {
            let scope = if bonus { Scope::Bonus } else { Scope::Total };
            let states = states.iter().map(|(kind, seconds)| {
                Ok(State { kind: *kind, seconds: seconds.map(|n| time(sheet, n)).transpose()?, within: None })
            });
            let states = states.collect::<Result<Vec<_>, String>>()?;
            let share = refund.map(|(at, name)| sheet.formula(at, name)).transpose()?;
            let given = share.map(|share| CooldownRefund {
                on: Trigger::Hit(slot),
                refund: Refund { what: Refunded::Itself, seconds: None, share: Some(algebra::scale(share, 0.01)) },
            });
            Mechanic::Evolves {
                slot,
                stat: StatRef { stat, scope, target: false },
                at: sheet.number(at)?,
                hits: standing(sheet, taken, hits)?,
                states,
                refunds: given.into_iter().collect(),
                marks: marks.map(|(at, name)| count(sheet, Num::Of(at, name))).transpose()?,
            }
        }
        Piece::CountsSooner { slot, seconds, every } => {
            Mechanic::CountsSooner { slot, seconds: sheet.formula(seconds.0, seconds.1)?, every: count(sheet, every)? }
        }
        Piece::CooldownDuring { slot, seconds, key, becomes } => {
            let becomes = algebra::by_rank(&sheet.formula(becomes.0, becomes.1)?).unwrap_or_default();
            let own = sheet.abilities.iter().find(|a| a.slot == key && a.form.is_none()).map(|a| a.cooldown.clone());
            let own = own.filter(|c| !c.is_empty()).ok_or_else(|| format!("no cooldown on {key:?}"))?;
            let at = |list: &[f64], i: usize| list.get(i).or(list.last()).copied().unwrap_or_default();
            // By the rank of the key that waits less.
            let less = (0..own.len().max(becomes.len())).map(|i| 1.0 - at(&becomes, i) / at(&own, i).max(f64::EPSILON));
            Mechanic::During {
                slot,
                seconds: Some(sheet.formula(seconds.0, seconds.1)?),
                on: vec![Trigger::Cast(key)],
                hits: Vec::new(),
                controls: Vec::new(),
                boosts: Vec::new(),
                states: Vec::new(),
                cooldown_less: Some(algebra::per_rank(less.map(|l| algebra::round(l.max(0.0))).collect())),
            }
        }
        Piece::Banks { slot, dealt, taken, least, most, seconds, healed } => {
            let share = |(at, name)| Ok::<_, String>(algebra::scale(sheet.formula(at, name)?, 0.01));
            let banks = Mechanic::Banks {
                slot,
                dealt: share(dealt)?,
                taken: share(taken)?,
                least: sheet.formula(least.0, least.1)?,
                most: sheet.formula(most.0, most.1)?,
                seconds: sheet.number(seconds)?,
                healed: share(healed)?,
            };
            for ability in sheet.abilities.iter_mut().filter(|a| a.slot == slot && a.form.is_none()) {
                ability.unresolved.retain(|u| !u.what.to_lowercase().starts_with("heal"));
            }
            banks
        }
        Piece::PastDeath { seconds, casts, attacks, hits, attack_speed } => {
            let seconds = sheet.number(seconds)?;
            let attack_speed = attack_speed.map(|speed| sheet.number(speed)).transpose()?;
            Mechanic::PastDeath { seconds, casts, attacks, hits: standing(sheet, taken, hits)?, attack_speed }
        }
        other => super::carry::build(sheet, other)?,
    })
}
