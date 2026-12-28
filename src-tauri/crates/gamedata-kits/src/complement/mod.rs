//! What the game's files do not say in numbers about how a champion works, written as data made
//! of reusable pieces. The numbers still come from the game, so a patch moves them; a name a
//! patch removes is reported instead of guessed.

mod add;
mod adjust;
mod aimed;
mod beside;
mod carry;
mod cast;
mod critical;
mod evolve;
mod find;
mod fix;
mod fixes;
mod goes;
mod grants;
mod ground;
mod growth;
mod mechanics;
mod needs;
mod pace;
mod parts;
mod piece;
mod primed;
mod refine;
mod rhythm;
mod shape;
mod spends;
mod stacks;
mod swaps;
mod table;
#[cfg(test)]
mod tests;
mod tune;
mod unlocks;
mod values;
pub(crate) mod whose;

use gamedata::kit::{Ability, Mechanic, Slot, When};

use crate::game::Records;
pub use aimed::of as attack;
use find::Sheet;
use mechanics::Taken;
use piece::{Fix, Piece};

/// The spells of a champion that belong to a key although its records do not say so.
pub fn forms(champion: &str) -> impl Iterator<Item = (Slot, &'static str)> {
    table::pieces(champion).iter().filter_map(|piece| match piece {
        Piece::Fix(Fix::Form(slot, spell)) => Some((*slot, *spell)),
        _ => None,
    })
}

/// Whether the champion's pieces already say how the passive works.
pub fn speaks_of_passive(champion: &str) -> bool {
    table::pieces(champion).iter().any(|piece| format!("{piece:?}").contains("\"P\""))
}

/// Whether holding the key makes it hit harder, hold longer, or reach or dash farther.
fn grows(ability: &Ability) -> bool {
    let near = [Some(ability.range.unwrap_or(0.0)), ability.dash.and_then(|dash| dash.distance)];
    let far = ability.charge.and_then(|charge| charge.reach);
    far.is_some_and(|far| near.into_iter().flatten().any(|near| far > near))
        || ability.hits.iter().any(|hit| hit.when == When::AtBest)
        || ability.controls.iter().any(|control| control.longest.is_some())
}

/// Applies the champion's pieces to the abilities read; what could not be applied goes to
/// `notes`.
pub fn apply(records: Records, abilities: &mut Vec<Ability>, notes: &mut Vec<String>) -> Vec<Mechanic> {
    let pieces = table::pieces(records.alias);
    let mut sheet = Sheet { records, abilities };
    let mut said = |why: String| notes.push(format!("complement: {why}"));
    for piece in pieces {
        let corrected = match piece {
            Piece::Fix(fix) => fixes::apply(&mut sheet, *fix),
            Piece::Goes(goes) => goes::apply(&mut sheet, *goes),
            _ => Ok(()),
        };
        if let Err(why) = corrected {
            said(why);
        }
    }
    whose::mark(&records, sheet.abilities);
    let mut taken = Taken::default();
    let mut mechanics = Vec::new();
    for piece in pieces.iter().filter(|p| !matches!(p, Piece::Fix(_) | Piece::Goes(_))) {
        match mechanics::build(&mut sheet, &mut taken, *piece) {
            Ok(mechanic) => mechanics.push(mechanic),
            Err(why) => said(why),
        }
    }
    for take in taken.hits {
        sheet.remove(take);
    }
    // Held for nothing that grows, a key does no more than what is already counted.
    sheet.abilities.iter_mut().filter(|ability| !grows(ability)).for_each(|ability| ability.charge = None);
    for piece in pieces {
        if let Piece::Counter { name, stacks: Some(game), .. } = piece {
            if let Err(why) = stacks::rename(sheet.abilities, &mut mechanics, game, name) {
                said(why);
            }
        }
    }
    mechanics
}
