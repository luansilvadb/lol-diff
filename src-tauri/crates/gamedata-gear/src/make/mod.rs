//! The tools recipes are written with, and running a recipe for both kinds of owner.

mod effects;
mod out;
mod reader;

pub use effects::*;
pub use out::{Out, PieceExt};
pub use reader::{hit, Read, Reader};

use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::record::Record;

/// How one effect works: it reads the numbers and writes the pieces.
pub type Recipe = fn(&Reader, &mut Out) -> Read<()>;

/// One effect to read: its name, its tooltip and the record with its numbers.
#[derive(Clone, Copy)]
pub struct Subject<'a> {
    pub record: &'a Record,
    pub name: &'a str,
    pub text: &'a str,
}

/// Runs `recipe` for a melee and for a ranged owner; where the pieces differ, the ranged one is
/// kept beside the melee one. A recipe that fails is listed as unresolved with its reason.
pub fn run(
    subject: Subject,
    used: &RefCell<BTreeSet<String>>,
    out: &mut Out,
    recipe: &dyn Fn(&Reader, &mut Out) -> Read<()>,
) {
    let reader = |ranged| Reader { record: subject.record, ranged, name: subject.name, text: subject.text, used };
    let mut melee = Out::default();
    let failed = recipe(&reader(false), &mut melee).err();
    let mut ranged = Out::default();
    let failed_ranged = recipe(&reader(true), &mut ranged).err();
    if let Some(why) = failed.or(failed_ranged) {
        out.unresolved(subject.name, &why);
    }
    for (piece, other) in melee.pieces.iter_mut().zip(ranged.pieces) {
        if *piece != other {
            piece.ranged = Some(Box::new(other));
        }
    }
    for (growth, other) in melee.growth.iter_mut().zip(ranged.growth) {
        if *growth != other {
            growth.ranged = Some(Box::new(other));
        }
    }
    for (utility, other) in melee.utility.iter_mut().zip(ranged.utility) {
        if utility.amount != other.amount {
            utility.ranged = other.amount;
        }
    }
    out.pieces.append(&mut melee.pieces);
    out.growth.append(&mut melee.growth);
    out.utility.append(&mut melee.utility);
    out.unresolved.append(&mut melee.unresolved);
    out.review.append(&mut melee.review);
}
