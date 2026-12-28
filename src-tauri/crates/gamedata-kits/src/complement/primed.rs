//! Pieces about what builds up before it goes off: stacks on a target, time between attacks,
//! charges, damage taken.

use gamedata::kit::Mechanic;

use super::adjust::time;
use super::find::Sheet;
use super::parts::{controls, count, lasting, many, Taken};
use super::piece::Piece;
use super::unlocks::certain;
use crate::formula::algebra;

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Primed { counted, needs, seconds, on, hits, controls: wanted } => Mechanic::Primed {
            counted: counted.to_vec(),
            needs: count(sheet, needs)?,
            seconds: lasting(sheet, seconds)?,
            on: on.to_vec(),
            hits: taken.take(sheet, hits)?,
            controls: certain(controls(sheet, wanted)?),
        },
        Piece::BuildsUp { seconds, least, most } => Mechanic::BuildsUp {
            seconds: sheet.number(seconds)?,
            least: taken.take(sheet, least)?,
            most: taken.take(sheet, most)?,
        },
        Piece::EachOnCooldown { count: held, counted, cooldown, hits } => Mechanic::EachOnCooldown {
            count: count(sheet, held)?,
            counted: counted.to_vec(),
            cooldown: time(sheet, cooldown)?,
            hits: taken.take(sheet, hits)?,
        },
        Piece::SpendsCharges { slot, gained_by } => {
            for ability in sheet.abilities.iter_mut().filter(|a| a.slot == slot) {
                ability.unresolved.retain(|u| u.what != "mechanic");
            }
            Mechanic::SpendsCharges { slot, gained_by: gained_by.to_vec() }
        }
        Piece::KeyHaste { by, slot, amount } => {
            Mechanic::KeyHaste { by, slot, amount: sheet.formula(amount.0, amount.1)? }
        }
        Piece::QuickerBy { slot, name, every, less } => Mechanic::QuickerBy {
            slot,
            name: name.to_string(),
            every: many(sheet, Some(every))?.unwrap_or(1),
            less: algebra::scale(sheet.formula(less.0, less.1)?, 0.01),
        },
        Piece::SpeedCap { cap, excess_to_attack_damage } => Mechanic::SpeedCap {
            cap: sheet.number(cap)?,
            excess_to_attack_damage: sheet.number(excess_to_attack_damage)?,
        },
        Piece::RevivedBy { slot, health, seconds } => {
            let cooldown = sheet.abilities.iter().find(|a| a.slot == slot).map(|a| a.cooldown.clone());
            let healed = taken.take(sheet, &[health])?.into_iter().next().ok_or("no hit")?;
            Mechanic::Revive {
                cooldown: cooldown.map(algebra::per_rank),
                health: healed.formula,
                seconds: Some(sheet.number(seconds)?),
                exposed: false,
            }
        }
        Piece::SplitsAttack { every, share, kind } => Mechanic::SplitsAttack {
            every: count(sheet, every)?,
            share: algebra::scale(sheet.formula(share.0, share.1)?, 0.01),
            kind,
        },
        Piece::KeepsDamage { slot, share, max, seconds, healed } => {
            for ability in sheet.abilities.iter_mut().filter(|a| a.slot == slot) {
                ability.unresolved.retain(|u| u.what != "shield");
            }
            Mechanic::KeepsDamage {
                slot,
                share: algebra::scale(sheet.formula(share.0, share.1)?, 0.01),
                max: max.map(|(at, name)| sheet.formula(at, name)).transpose()?,
                seconds: sheet.number(seconds)?,
                healed: healed
                    .map(|(at, name)| sheet.formula(at, name).map(|f| algebra::scale(f, 0.01)))
                    .transpose()?,
            }
        }
        other => return Err(format!("{other:?} is built elsewhere")),
    })
}
