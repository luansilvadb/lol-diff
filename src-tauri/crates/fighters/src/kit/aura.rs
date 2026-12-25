//! What a key gives to everyone near the champion while the rest of it reaches farther. The simulator
//! puts the whole of an ability in one place, so this part is one of its own, set off by the cast.

use combat::{Ability, Effect, Event};
use gamedata::kit::{self, Hit};

use super::{hits, whom, Key};
use crate::context::Ctx;

/// How far around the champion this hit gets, when that is not where the ability goes. With nobody
/// else there it makes no difference.
pub(super) fn apart(ctx: &Ctx, sheet: &kit::Ability, hit: &Hit) -> Option<f64> {
    sheet.within(&hit.source).filter(|_| !ctx.who.alone)
}

pub(super) fn effect(ctx: &Ctx, key: &Key, way: &hits::Way) -> Option<Effect> {
    let from = format!("{:?}", key.slot);
    let mut width: f64 = 0.0;
    let mut gifts = Vec::new();
    for (hit, share) in hits::counting(ctx, &from, &key.sheet.hits, key.rank) {
        if let Some(radius) = apart(ctx, key.sheet, hit) {
            width = width.max(radius);
            gifts.push((key.sheet.whom(&hit.source), hits::packet(ctx, hit, way, share)));
        }
    }
    let packets = whom::settle(ctx, &from, gifts);
    let on = Event::Cast(ctx.who.casts.of(key.slot));
    let does = Ability { packets, width, ..Default::default() };
    (!does.packets.is_empty()).then(|| Effect::Triggered { on, when: Vec::new(), does: Box::new(does) })
}
