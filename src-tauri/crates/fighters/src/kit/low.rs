//! Blows that do more to whoever has little health left.

use combat::{Condition, Counted, Delivery, Effect, Event};
use gamedata::kit::{Hit, Timing, When};

use super::hits::{self, Way};
use super::Key;
use crate::context::Ctx;
use crate::formula::{scaled, sum};
use crate::guess;

/// What the key does to those below the line beside what it does to anyone, whose place it takes.
pub(super) fn more(ctx: &Ctx, key: &Key, way: &Way) -> Vec<Effect> {
    let landed = Counted::ability(usize::from(key.index));
    let mut out = Vec::new();
    for (hit, below) in key.sheet.hits.iter().filter_map(|hit| Some((hit, hit.below?))) {
        let mut packet = hits::packet(ctx, hit, way, 1.0);
        // What it does to every attack comes with each of them, on its own.
        let on = Event::Counted(if hit.timing == Timing::PerAttack { Counted::ATTACKS } else { landed });
        packet.delivery = if hit.timing == Timing::PerAttack { Delivery::Instant } else { packet.delivery };
        // What is there only sometimes comes on top of the one as of the other.
        let extra = |other: &Hit| key.sheet.depends.iter().any(|part| part.what == other.source);
        let ordinary = |other: &&Hit| {
            other.when == When::Always && other.kind == hit.kind && other.timing == hit.timing && !extra(other)
        };
        for instead in key.sheet.hits.iter().filter(ordinary) {
            let less = scaled(hits::packet(ctx, instead, way, 1.0).amount, -1.0);
            packet.amount = sum(packet.amount, less);
        }
        let does = combat::Ability { packets: vec![packet], range: guess::FAR, ..Default::default() };
        out.push(Effect::Triggered { on, when: vec![Condition::TargetBelow(below)], does: Box::new(does) });
    }
    out
}
