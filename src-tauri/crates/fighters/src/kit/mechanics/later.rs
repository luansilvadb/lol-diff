//! What a key does a while after it landed: the end of a chain, ground that goes off again.

use combat::{Ability, Aim, Delivery, Effect, Event, Shape};
use gamedata::kit::{Control, ControlKind, Hit, Kit, Mechanic, Slot, Timing, Trigger, When};

use super::PASSIVE;
use crate::context::Ctx;
use crate::guess;
use crate::kit::cast::targets;
use crate::kit::{boost, control, heals, hits, rank, shove};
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
    let (stacks, seconds) = gathered(ctx, kit, dealt, *seconds);
    let way = hits::Way { rank, stacks, ..Default::default() };
    let packets = hits::counting(ctx, PASSIVE, dealt, rank);
    let mut does = Ability {
        packets: packets.into_iter().map(|(hit, share)| hits::packet(ctx, hit, &way, share)).collect(),
        range: guess::FAR,
        lands_after: seconds,
        // Who can leave in time walks out of it as out of anything put on the ground.
        aimed: within.is_some(),
        width: within.unwrap_or(0.0),
        ..Default::default()
    };
    let found = kit.abilities.iter().find(|a| a.slot == *slot && a.form.is_none());
    let found = found.map(|sheet| rank::reaching(sheet, rank));
    let sheet = found.as_deref();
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
    // Toward the champion or the middle of the zone: how far, nothing says. No farther than the zone
    // they had to stay in, nor than a throw of unknown length goes.
    let reach = within.or(sheet.and_then(|a| a.range)).unwrap_or(0.0).min(guess::PUSHED);
    does.packets.extend(shove::thrown(controls, reach));
    if let Some(sheet) = sheet.filter(|_| sleeps(controls)) {
        let lost = sheet.shreds.iter().flat_map(|shred| boost::shred(ctx, shred, rank, Aim::Enemy));
        does.packets.extend(lost);
    }
    // What a later part gives back waits for it to find someone.
    does.heals_on_hit = heals::by_hitting(&does);
    Some(does)
}

/// Whether a later part of the key puts its target to sleep: what it loses meanwhile comes with it.
pub(crate) fn sleeps_later(kit: &Kit, slot: Slot) -> bool {
    kit.mechanics.iter().any(|mechanic| match mechanic {
        Mechanic::Later { slot: of, controls, .. } if *of == slot => sleeps(controls),
        _ => false,
    })
}

fn sleeps(controls: &[Control]) -> bool {
    controls.iter().any(|control| control.kind == ControlKind::Sleep && !control.conditional)
}

/// Whether the key lands on whoever is around it and a part of it comes back to them later.
pub(crate) fn comes_back(kit: &Kit, slot: Slot) -> bool {
    strikes_first(kit, slot)
        && kit.mechanics.iter().any(|mechanic| matches!(mechanic, Mechanic::Later { slot: of, .. } if *of == slot))
}

/// The stacks that what lands on the target meanwhile leaves, for a part that grows with them, and
/// how long it takes: with all it can hold it goes off at once.
fn gathered(ctx: &Ctx, kit: &Kit, dealt: &[Hit], seconds: f64) -> (f64, f64) {
    if !dealt.iter().any(|hit| hit.timing == Timing::PerStack) {
        return (0.0, seconds);
    }
    let held = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Stored { counted, release: None, max: Some(max), .. } => Some((counted, f64::from(*max))),
        _ => None,
    });
    let Some((counted, most)) = held else { return (0.0, seconds) };
    let by = words::counted(&ctx.who.casts, counted);
    let attacks = if by.attacks { ctx.stats().attack_speed } else { 0.0 };
    let casts = &ctx.who.casts;
    let keys = casts.slots.iter().zip(casts.paces).filter(|(slot, _)| **slot & by.abilities != 0);
    let pace = attacks + keys.map(|(_, pace)| pace).sum::<f64>();
    ((pace * seconds).min(most), seconds.min(most / pace.max(f64::EPSILON)))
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
