//! A recipe whose numbers are gone from the record, as a patch that renames or remakes an effect
//! leaves it. The same number under another name is found through the text; an effect that was
//! remade is read from its text like a new one. Either way it is up for review, and nothing here
//! runs while the recipe finds all it asks for.

use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::auto;
use crate::make::{attempt, run, Out, RecipeRef, Subject, NO_VALUE};
use crate::record::Record;
use crate::text::markers;

/// Last words that name what a number measures. A share or an amount of damage has none, and its
/// new name may well come with a new unit: those are never taken for one another.
const MEASURES: [&str; 6] = ["duration", "cooldown", "seconds", "radius", "range", "stacks"];

/// The name the recipe asks by, and the one the record has now.
struct Renamed {
    old: String,
    new: String,
}

// The only number of the text that measures the same thing and that nobody asked for.
fn successor(subject: Subject, old: &str, asked: &BTreeSet<String>, found: &[Renamed]) -> Option<String> {
    let old = old.to_lowercase();
    let measure = MEASURES.iter().find(|measure| old.ends_with(**measure))?;
    let free = |name: &String| {
        name.ends_with(measure)
            && !asked.contains(name)
            && !found.iter().any(|renamed| renamed.new == *name)
            && subject.record.value(name).is_some_and(|value| value > 0.0)
    };
    let names: BTreeSet<String> = markers(subject.text).into_iter().map(|marker| marker.name).filter(free).collect();
    let mut names = names.into_iter();
    names.next().filter(|_| names.next().is_none())
}

/// The record with the lost numbers under the names the recipe knows; `None` where one has no
/// clear successor, or the recipe turns out to ask for that one as well.
fn renamed(subject: Subject, recipe: &RecipeRef) -> Option<(Record, Vec<Renamed>)> {
    let mut record = subject.record.clone();
    let mut found: Vec<Renamed> = Vec::new();
    loop {
        let (asked, failed) = attempt(Subject { record: &record, ..subject }, recipe);
        let Some(why) = failed else {
            let own = |renamed: &Renamed| asked.contains(&renamed.new);
            return (!found.is_empty() && !found.iter().any(own)).then_some((record, found));
        };
        let old = why.strip_prefix(NO_VALUE)?;
        let new = successor(subject, old, &asked, &found)?;
        record.also_called(&new, old);
        found.push(Renamed { old: old.to_string(), new });
    }
}

fn understood(out: &Out) -> bool {
    !out.pieces.is_empty() || !out.growth.is_empty()
}

/// Runs `recipe`, or what stands in for it where it no longer fits the record.
pub fn read(subject: Subject, active: bool, used: &RefCell<BTreeSet<String>>, out: &mut Out, recipe: &RecipeRef) {
    let (_, failed) = attempt(subject, recipe);
    let Some(why) = failed else { return run(subject, used, out, recipe) };
    if let Some((record, names)) = renamed(subject, recipe) {
        run(Subject { record: &record, ..subject }, used, out, recipe);
        for Renamed { old, new } in names {
            out.review(format!("{}: {old} is gone from the record, and {new} was read in its place", subject.name));
            used.borrow_mut().insert(new);
        }
        return;
    }
    let (mut told, taken) = (Out::default(), RefCell::default());
    let note = format!("its recipe no longer fits ({why}), so it was read from its text");
    auto::read(subject, active, &note, &taken, &mut told);
    if understood(&told) {
        out.append(told);
        used.borrow_mut().extend(taken.into_inner());
    } else {
        run(subject, used, out, recipe);
    }
}
