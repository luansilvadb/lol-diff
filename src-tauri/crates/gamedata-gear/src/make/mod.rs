//! The tools recipes are written with, and running a recipe for both kinds of owner.

mod effects;
mod out;
mod reader;

pub use effects::*;
pub use out::{Out, PieceExt, ONE_BUFF};
pub use reader::{hit, Read, Reader, NO_VALUE};

use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::record::Record;

/// How one effect works: it reads the numbers and writes the pieces.
pub type Recipe = fn(&Reader, &mut Out) -> Read<()>;

/// A recipe however it was built.
pub type RecipeRef = dyn Fn(&Reader, &mut Out) -> Read<()>;

/// One effect to read: its name, its tooltip and the record with its numbers.
#[derive(Clone, Copy)]
pub struct Subject<'a> {
    pub record: &'a Record,
    pub name: &'a str,
    pub text: &'a str,
}

// Runs `recipe` for a melee and for a ranged owner; where the pieces differ, the ranged one is
// kept beside the melee one. A recipe that fails is listed as unresolved with its reason.
fn both(subject: Subject, asked: &RefCell<BTreeSet<String>>, recipe: &RecipeRef) -> Out {
    let reader = |ranged| Reader { record: subject.record, ranged, name: subject.name, text: subject.text, asked };
    let mut melee = Out::default();
    let failed = recipe(&reader(false), &mut melee).err();
    let mut ranged = Out::default();
    let failed_ranged = recipe(&reader(true), &mut ranged).err();
    if let Some(why) = failed.or(failed_ranged) {
        melee.unresolved(subject.name, &why);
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
    melee
}

/// Everything `recipe` asks for, and why it cannot be done where it cannot.
pub fn attempt(subject: Subject, recipe: &RecipeRef) -> (BTreeSet<String>, Option<String>) {
    let asked = RefCell::new(BTreeSet::new());
    let Subject { record, name, text } = subject;
    let fails = |ranged| recipe(&Reader { record, ranged, name, text, asked: &asked }, &mut Out::default()).err();
    let failed = [false, true].into_iter().find_map(fails);
    (asked.into_inner(), failed)
}

// Whether a fight would read the same from the two.
fn same(one: &Out, other: &Out) -> bool {
    one.pieces == other.pieces && one.growth == other.growth && one.utility == other.utility
}

/// Runs `recipe` into `out`, and adds to `used` the numbers that reached it. Asking for a number
/// is not using it: it is used where changing it changes a piece, a growth or a utility.
pub fn run(subject: Subject, used: &RefCell<BTreeSet<String>>, out: &mut Out, recipe: &RecipeRef) {
    let asked = RefCell::new(BTreeSet::new());
    let made = both(subject, &asked, recipe);
    for name in asked.into_inner() {
        let Some(record) = subject.record.nudged(&name) else { continue };
        let changed = both(Subject { record: &record, ..subject }, &RefCell::default(), recipe);
        if !same(&made, &changed) {
            used.borrow_mut().insert(name);
        }
    }
    out.append(made);
}
