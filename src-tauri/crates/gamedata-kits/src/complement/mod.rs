//! What the game's files do not say in numbers about how a champion works, written as data made
//! of reusable pieces. The numbers still come from the game, so a patch moves them; a name a
//! patch removes is reported instead of guessed.

mod add;
mod find;
mod fix;
mod fixes;
mod mechanics;
mod parts;
mod piece;
mod table;

use gamedata::kit::{Ability, Mechanic, Slot};

use crate::game::Records;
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

/// Applies the champion's pieces to the abilities read; what could not be applied goes to
/// `notes`.
pub fn apply(records: Records, abilities: &mut Vec<Ability>, notes: &mut Vec<String>) -> Vec<Mechanic> {
    let pieces = table::pieces(records.alias);
    let mut sheet = Sheet { records, abilities };
    let mut said = |why: String| notes.push(format!("complement: {why}"));
    for piece in pieces {
        if let Piece::Fix(fix) = piece {
            if let Err(why) = fixes::apply(&mut sheet, *fix) {
                said(why);
            }
        }
    }
    let mut taken = Taken::default();
    let mut mechanics = Vec::new();
    for piece in pieces.iter().filter(|p| !matches!(p, Piece::Fix(_))) {
        match mechanics::build(&mut sheet, &mut taken, *piece) {
            Ok(mechanic) => mechanics.push(mechanic),
            Err(why) => said(why),
        }
    }
    for take in taken.hits {
        sheet.remove(take);
    }
    mechanics
}
