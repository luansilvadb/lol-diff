//! The pieces of one record's tooltip: each named effect through its recipe, or read from the
//! tags of its text where no recipe was written.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::recipes;
use crate::auto;
use crate::fallback;
use crate::make::{run, Out, Subject};
use crate::record::Record;
use crate::text::{blocks, effects_of, Block};

/// One heading written twice, as some tooltips do, is one effect.
fn merged(found: Vec<Block>) -> Vec<Block> {
    let mut merged: Vec<Block> = Vec::new();
    for block in found {
        match merged.iter_mut().find(|known| known.name == block.name) {
            Some(known) => {
                known.body.push('\n');
                known.body.push_str(&block.body);
                known.active |= block.active;
            }
            None => merged.push(block),
        }
    }
    merged
}

pub struct Effects {
    pub out: Out,
    /// The names of the record's values the recipes and the auto reader took.
    pub used: BTreeSet<String>,
    pub blocks: Vec<Block>,
}

/// `name` is the item's, for text that comes before any heading.
pub fn read(record: &Record, name: &str, tooltip: &str) -> Effects {
    let blocks = merged(blocks(&effects_of(tooltip), name));
    let used = RefCell::new(BTreeSet::new());
    let mut out = Out::default();
    for block in &blocks {
        let subject = Subject { record, name: &block.name, text: &block.body };
        match recipes::recipe(&block.name) {
            Some(recipe) => fallback::read(subject, block.active, &used, &mut out, &recipe),
            None => auto::read(subject, block.active, auto::NEW, &used, &mut out),
        }
    }
    if let Some(recipe) = recipes::unnamed(name) {
        run(Subject { record, name, text: "" }, &used, &mut out, &recipe);
    }
    Effects { out, used: used.into_inner(), blocks }
}
