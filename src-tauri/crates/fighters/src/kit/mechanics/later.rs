//! What a key does a while after it landed: the end of a chain, ground that goes off again.

use combat::{Ability, Delivery, Effect, Event, Shape};
use gamedata::kit::{Kit, Mechanic, Slot, Trigger, When};

use super::PASSIVE;
use crate::context::Ctx;
use crate::guess;
use crate::kit::cast::targets;
use crate::kit::{control, hits};
use crate::words;

/// The later parts of `slot`, each as something of its own that lands by itself.
pub(crate) fn parts(ctx: &Ctx, kit: &Kit, slot: Slot) -> Vec<Ability> {
    let rank = ctx.who.rank(slot);
    let mine =
        kit.mechanics.iter().filter(|mechanic| matches!(mechanic, Mechanic::Later { slot: of, .. } if *of == slot));
    mine.filter_map(|mechanic| part(ctx, kit, mechanic, rank)).collect()
}

fn part(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Option<Ability> {
    let Mechanic::Later { slot, seconds, within, hits: dealt, controls } = mechanic else { return None };
    let way = hits::Way { rank, ..Default::default() };
    let packets = hits::counting(ctx, PASSIVE, dealt, rank);
    let mut does = Ability {
        packets: packets.into_iter().map(|(hit, share)| hits::packet(ctx, hit, &way, share)).collect(),
        range: guess::FAR,
        lands_after: *seconds,
        // Who can leave in time walks out of it as out of anything put on the ground.
        aimed: within.is_some(),
        width: within.unwrap_or(0.0),
        ..Default::default()
    };
    let sheet = kit.abilities.iter().find(|a| a.slot == *slot && a.form.is_none());
    if let (false, None, Some(sheet)) = (strikes_first(kit, *slot), within, sheet) {
        // The key only sticks it to whom it reaches, and from there nobody walks out of it. The
        // simulator has no wait that cannot be walked out of but that of damage that takes its time.
        does.lands_after = 0.0;
        (does.aimed, does.width) = (sheet.aimed, sheet.width.unwrap_or(0.0));
        does.projectile_speed = sheet.missile_speed.unwrap_or(0.0);
        does.range = sheet.range.unwrap_or(guess::FAR);
        does.shape = targets(sheet.target).map_or(Shape::Single, |targets| Shape::Area { targets });
        does.packets.iter_mut().for_each(|packet| packet.delivery = Delivery::OverTime { seconds: seconds.max(0.25) });
    } else if !strikes_first(kit, *slot) {
        // Nobody was hit yet: it finds whoever is around by then.
        does.range = within.or(sheet.and_then(|a| a.range)).unwrap_or(0.0);
        does.shape = Shape::Area { targets: guess::AREA_TARGETS };
    }
    control::held(ctx, &format!("{slot:?}"), controls, rank).join(&mut does);
    Some(does)
}

/// Whether the key itself lands on an enemy, whom the later part then finds again.
fn strikes_first(kit: &Kit, slot: Slot) -> bool {
    kit.abilities.iter().filter(|a| a.slot == slot).any(|a| {
        a.hits.iter().any(|hit| words::damage(hit.kind).is_some() && hit.when != When::IfCondition)
            || a.controls.iter().any(|control| !control.conditional)
    })
}

pub(super) fn effect(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::Later { slot, .. } = mechanic else { return Vec::new() };
    let events = words::counted(&ctx.who.casts, &[Trigger::Hit(*slot)]);
    let on = if strikes_first(kit, *slot) { Event::Counted(events) } else { Event::Cast(events.abilities) };
    let does = part(ctx, kit, mechanic, rank);
    does.map(|does| Effect::Triggered { on, when: Vec::new(), does: Box::new(does) }).into_iter().collect()
}
