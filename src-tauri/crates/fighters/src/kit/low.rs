//! Blows that do more to whoever has little health left.

use combat::{Condition, Counted, Effect, Event};
use gamedata::kit::{Hit, When};

use super::hits::{self, Way};
use super::Key;
use crate::context::Ctx;
use crate::formula::{scaled, sum};
use crate::guess;

/// What the key does to those below the line beside what it does to anyone, whose place it takes.
pub(super) fn more(ctx: &Ctx, key: &Key, way: &Way) -> Vec<Effect> {
    let on = Event::Counted(Counted::ability(usize::from(key.index)));
    let mut out = Vec::new();
    for (hit, below) in key.sheet.hits.iter().filter_map(|hit| Some((hit, hit.below?))) {
        let mut packet = hits::packet(ctx, hit, way, 1.0);
        let ordinary = |other: &&Hit| other.when == When::Always && other.kind == hit.kind;
        for instead in key.sheet.hits.iter().filter(ordinary) {
            let less = scaled(hits::packet(ctx, instead, way, 1.0).amount, -1.0);
            packet.amount = sum(packet.amount, less);
        }
        let does = combat::Ability { packets: vec![packet], range: guess::FAR, ..Default::default() };
        out.push(Effect::Triggered { on, when: vec![Condition::TargetBelow(below)], does: Box::new(does) });
    }
    out
}
