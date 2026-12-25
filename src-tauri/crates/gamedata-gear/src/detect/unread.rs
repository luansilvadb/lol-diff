//! Numbers the text shows or the record holds that nothing took, leaving out what only repeats a
//! number taken under another name.

use std::cell::RefCell;
use std::collections::BTreeSet;

use gamedata::gear::Stats;

use super::{explained, Finding};
use crate::calc::Calc;
use crate::record::{hashed, Record};
use crate::text::{markers, Block};

// Shown only to say how much the player's own regeneration is.
const FROM_STATS: [&str; 2] = ["flathpregenmod", "flatmpregenmod"];

fn taken(used: &BTreeSet<String>, name: &str) -> bool {
    used.contains(name) || used.contains(&hashed(name))
}

// A calculation is taken where every value it is made of was.
fn repeats(record: &Record, used: &BTreeSet<String>, name: &str) -> bool {
    let seen = RefCell::new(Vec::new());
    let read = |value: &str| seen.borrow_mut().push(value.to_lowercase());
    let calc = Calc { record, ranged: false, read: &read };
    let worked = calc.named(name, 0).is_ok();
    let seen = seen.into_inner();
    worked && !seen.is_empty() && seen.iter().all(|value| taken(used, value))
}

// The display's own forms of a number: a melee and ranged pair shown as one, or a tooltip copy.
fn display_only(used: &BTreeSet<String>, name: &str) -> bool {
    let paired = ["melee", "ranged"]
        .iter()
        .any(|kind| taken(used, &format!("{name}{kind}")) || taken(used, &format!("{kind}{name}")));
    paired || name.ends_with("split") || name.ends_with("tooltip") || name.ends_with("tooltiponly")
}

// What the text shows and no piece holds.
fn unshown(blocks: &[Block], record: &Record, used: &BTreeSet<String>) -> Vec<String> {
    let shown: BTreeSet<String> = blocks.iter().flat_map(|b| markers(&b.body)).map(|m| m.name).collect();
    let lost = shown.into_iter().filter(|name| {
        !taken(used, name)
            && !FROM_STATS.contains(&name.as_str())
            && !display_only(used, name)
            && !repeats(record, used, name)
    });
    lost.collect()
}

// The record's values that reached no piece: a way an effect the text does not mention shows up.
fn idle<'a>(stats: Option<&Stats>, record: &'a Record, used: &BTreeSet<String>) -> Vec<&'a str> {
    let stat = |value: f64| stats.into_iter().flat_map(Stats::values).any(|held| (held - value).abs() < 1e-6);
    let idle = record.value_names().filter(|name| {
        !taken(used, name)
            && !name.starts_with('{')
            // Feats of Strength bookkeeping, which decides who may upgrade their boots.
            && !name.starts_with("feats")
            && !display_only(used, name)
            && !record.value(name).is_some_and(stat)
    });
    idle.collect()
}

/// Every number with no piece and no explanation, and every explanation with no number.
pub fn numbers(
    subject: &str,
    blocks: &[Block],
    stats: Option<&Stats>,
    record: &Record,
    used: &BTreeSet<String>,
) -> Vec<Finding> {
    let (shown, held) = (unshown(blocks, record, used), idle(stats, record, used));
    let every: Vec<&str> = shown.iter().map(String::as_str).chain(held.iter().copied()).collect();
    let mut found = explained::stale(subject, &every);
    let open = |name: &&str| !explained::explains(subject, record, used, name);
    let text = shown.iter().map(String::as_str).filter(open);
    found.extend(text.map(|name| Finding::new(subject, format!("the text shows {name}, which nothing reads"))));
    let values: Vec<&str> = held.into_iter().filter(open).collect();
    if !values.is_empty() {
        found.push(Finding::new(subject, format!("values nothing reads: {}", values.join(", "))));
    }
    found
}
