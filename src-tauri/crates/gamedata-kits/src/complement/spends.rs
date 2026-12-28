//! The pieces about what mana and energy cost and give back.

use gamedata::kit::{Formula, Mechanic, Slot};

use super::find::Sheet;
use super::piece::{Num, Piece, Restore};

pub fn build(sheet: &mut Sheet, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::CostGrows { slot, factor, step, most, seconds } => Mechanic::CostGrows {
            slot,
            factor: sheet.number(factor)?,
            step: sheet.number(step)?,
            most: sheet.number(most)?,
            seconds: sheet.number(seconds)?,
        },
        Piece::Restores(row) => restores(sheet, row)?,
        other => return Err(format!("{other:?} builds no mechanic")),
    })
}

fn restores(sheet: &mut Sheet, row: Restore) -> Result<Mechanic, String> {
    let of_cost = match row.of_cost {
        Some((slot, share)) => Some((slot, sheet.number(share)?)),
        None => None,
    };
    let number = |num: Num| sheet.number(num);
    let (share, every, over) = (number(row.share)?, number(row.every)?, number(row.over)?);
    let amount = match row.amount {
        Some((at, name)) => sheet.formula(at, name)?,
        None => Formula::default(),
    };
    let Restore { slot, on, of_missing, per_enemy, woven, ally, .. } = row;
    covered(sheet, slot);
    Ok(Mechanic::Restores { slot, on: on.to_vec(), amount, of_missing, per_enemy, of_cost, woven, share, every, over, ally })
}

/// What the reading left open about the resource of that key is what the piece now says.
fn covered(sheet: &mut Sheet, slot: Slot) {
    for ability in sheet.abilities.iter_mut().filter(|a| a.slot == slot) {
        ability.unresolved.retain(|u| {
            let what = u.what.to_lowercase();
            !(what.contains("mana") || what.contains("energy"))
        });
    }
}
