//! An ability of the sheet as one the simulator casts.

use combat::{Aim, Effect, Packet, PacketEffect, Rule, Shape};
use gamedata::gear::{Refund, Refunded};
use gamedata::kit::{Ability, Kit, Mechanic, Resource, Slot, Target, Timing, Trigger, When};

use super::keys::Key;
use super::mechanics::event;
use super::{boost, control, cooldown, hits, leap, slot, whom};
use crate::around;
use crate::context::Ctx;
use crate::formula::{lower, number};
use crate::guess;
use crate::left_out::{LeftOut, Why};

pub(crate) fn ability(ctx: &Ctx, kit: &Kit, key: &Key) -> combat::Ability {
    let (sheet, rank) = (key.sheet, key.rank);
    let from = format!("{:?}", key.slot);
    let way = way(ctx, kit, key);
    let mut out = combat::Ability {
        mana_cost: mana(sheet, rank),
        cast_time: if waits_for_an_attack(sheet) { 0.0 } else { sheet.cast_time },
        range: reach(sheet),
        projectile_speed: sheet.missile_speed.unwrap_or(0.0),
        aimed: sheet.aimed,
        width: sheet.width.unwrap_or(0.0),
        lands_after: sheet.lands_after.unwrap_or(0.0),
        resets_attack: boost::resets(&sheet.states),
        ..Default::default()
    };
    leap::put(ctx, &from, &kit.attack, sheet, &mut out);
    cooldown::set(ctx, kit, key, &way, &mut out);
    let mut gifts: Vec<whom::Gift> = Vec::new();

    for (hit, share) in hits::counting(ctx, &from, &sheet.hits, rank) {
        if stays(hit, &way) {
            continue;
        }
        if hit.on_hit && matches!(hit.timing, Timing::Instant | Timing::Over(_) | Timing::Every { .. }) {
            out.on_hit = out.on_hit.max(1.0);
        }
        let packet = hits::packet(ctx, hit, &way, share);
        if packet.aim == Aim::Caster {
            gifts.push((sheet.whom(&hit.source), packet));
        } else {
            out.packets.push(packet);
        }
    }
    control::held(ctx, &from, &sheet.controls, rank).join(&mut out);
    let lasts = way.seconds.unwrap_or(guess::LASTING_SECONDS);
    for raised in &sheet.boosts {
        if raised.conditional {
            ctx.note(|| LeftOut::new(&from, format!("{:?}", raised.stat), Why::Conditional, 0.0));
            continue;
        }
        if raised.duration.is_none() && way.seconds.is_none() {
            ctx.note(|| LeftOut::new(&from, format!("how long {:?} lasts", raised.stat), Why::Guessed, lasts));
        }
        let seconds = boost::seconds(ctx, raised.duration.as_ref(), rank, lasts);
        let packet = boost::own(ctx, &from, raised, rank, seconds);
        gifts.extend(packet.map(|packet| (whom::named(sheet, &raised.stat), packet)));
    }
    for given in &sheet.states {
        let packet = boost::state(ctx, &from, given, rank, way.seconds);
        gifts.extend(packet.map(|packet| (whom::named(sheet, &given.kind), packet)));
    }
    out.packets.extend(whom::settle(ctx, &from, gifts));
    out.packets.extend(sheet.shreds.iter().flat_map(|shred| boost::shred(ctx, shred, rank, Aim::Enemy)));
    let by_itself = |on: Trigger| matches!(on, Trigger::Hit(s) | Trigger::Cast(s) if s == key.slot);
    for refund in sheet.refunds.iter().filter(|refund| by_itself(refund.on)) {
        out.packets.extend(give_back(ctx, &refund.refund, rank, ctx.who.casts.of(key.slot)));
    }
    if key.main {
        for mechanic in &kit.mechanics {
            slot::extend(ctx, kit, key, mechanic, &way, &mut out);
        }
    }
    out.shape = shape(sheet, &out);
    if sheet.either {
        whom::one_use(ctx, &from, &mut out);
    }
    around::pressed(&mut out, sheet.target == Target::Line);
    out
}

/// On attacks for good, not for as long as something lasts: the passive half of an ability.
pub(crate) fn stays(hit: &gamedata::kit::Hit, way: &hits::Way) -> bool {
    hit.timing == Timing::PerAttack && way.seconds.is_none() && way.attacks.is_none()
}

/// How the hits of a key arrive, from the rest of its sheet and the mechanics that speak of it.
pub(crate) fn way(ctx: &Ctx, kit: &Kit, key: &Key) -> hits::Way {
    let (sheet, rank) = (key.sheet, key.rank);
    let mut seconds: Option<f64> = sheet.empowered.and_then(|e| e.seconds);
    let mut longer = |more: Option<f64>| {
        if let Some(more) = more.filter(|more| *more > 0.0) {
            seconds = Some(seconds.map_or(more, |known| known.max(more)));
        }
    };
    for raised in sheet.boosts.iter().filter(|raised| !raised.conditional) {
        longer(raised.duration.as_ref().map(|given| number(ctx, given, rank)));
    }
    let mut stacks = f64::from(cooldown::held(sheet, rank).unwrap_or(1).max(1));
    for mechanic in &kit.mechanics {
        match mechanic {
            Mechanic::During { slot, seconds, .. } if *slot == key.slot => {
                longer(seconds.as_ref().map(|given| number(ctx, given, rank)));
            }
            Mechanic::Transform { slot: Some(slot), seconds, .. } if *slot == key.slot => {
                longer(seconds.or(Some(guess::TRANSFORMED_SECONDS)));
            }
            Mechanic::Stored { max: Some(max), .. } => {
                stacks = (f64::from(*max) * guess::STACKS_HELD).max(1.0);
            }
            _ => {}
        }
    }
    let attacks = sheet.empowered.map(|empowered| f64::from(empowered.attacks));
    hits::Way { rank, seconds, attacks, stacks }
}

fn mana(sheet: &Ability, rank: u8) -> f64 {
    let cost = sheet.cost.get(usize::from(rank) - 1).or(sheet.cost.last()).copied().unwrap_or(0.0);
    if sheet.resource == Resource::Mana {
        cost.max(0.0)
    } else {
        0.0
    }
}

/// It only changes the next attack, which pays for the time.
fn waits_for_an_attack(sheet: &Ability) -> bool {
    let mut damaging = sheet.hits.iter().filter(|hit| hit.when == When::Always).peekable();
    damaging.peek().is_some() && damaging.all(|hit| hit.timing == Timing::NextAttack)
}

/// Without a range of its own it reaches as far as an attack, or across the map for an ultimate
/// that is aimed at someone.
fn reach(sheet: &Ability) -> f64 {
    let global = sheet.slot == Slot::R && !matches!(sheet.target, Target::SelfCast | Target::Ally);
    sheet.range.unwrap_or(if global { guess::FAR } else { 0.0 })
}

fn shape(sheet: &Ability, cast: &combat::Ability) -> Shape {
    let harms = |packet: &Packet| matches!(packet.effect, PacketEffect::Damage(_)) && packet.aim == Aim::Enemy;
    let targets = match sheet.target {
        Target::Single | Target::Ally => return Shape::Single,
        // Around the champion, or on its attacks, which the shape says nothing about.
        Target::SelfCast if !cast.packets.iter().any(harms) => return Shape::Single,
        Target::SelfCast | Target::Area => guess::AREA_TARGETS,
        Target::Line => guess::LINE_TARGETS,
        Target::Cone => guess::CONE_TARGETS,
    };
    Shape::Area { targets }
}

/// Cooldown given back, to the abilities the refund names; `itself` is the mask of its own.
pub(crate) fn give_back(ctx: &Ctx, refund: &Refund, rank: u8, itself: u16) -> Option<Packet> {
    let casts = &ctx.who.casts;
    let abilities = match refund.what {
        Refunded::Itself => itself,
        Refunded::BasicAbilities => casts.basic(),
        Refunded::Ultimate => casts.of(Slot::R),
        Refunded::Abilities => casts.own(),
    };
    let (amount, share) = match (&refund.seconds, &refund.share) {
        (Some(seconds), _) => (seconds, false),
        (None, share) => (share.as_ref()?, true),
    };
    let packet = boost::packet(PacketEffect::Refund { abilities, share }, lower(ctx, amount, rank), Aim::Caster);
    (abilities != 0).then_some(packet)
}

/// What lasts all fight because of a key: a cooldown attack speed shortens, and time given back
/// by something other than the key itself.
pub(super) fn rules(ctx: &Ctx, key: &Key) -> Vec<Effect> {
    let itself = 1u16 << key.index;
    let mut out = Vec::new();
    if let Some(faster) = key.sheet.cooldown_by_attack_speed {
        let (per_bonus, at_most) = (faster.per_bonus, faster.at_most);
        out.push(Effect::Rule(Rule::Tempo { abilities: itself, per_bonus, at_most }));
    }
    let by_itself = |on: Trigger| matches!(on, Trigger::Hit(s) | Trigger::Cast(s) if s == key.slot);
    for refund in key.sheet.refunds.iter().filter(|refund| !by_itself(refund.on)) {
        let packets = give_back(ctx, &refund.refund, key.rank, itself).into_iter().collect();
        out.extend(hits::whenever(event(ctx, &[refund.on]), 0.0, packets));
    }
    out
}
