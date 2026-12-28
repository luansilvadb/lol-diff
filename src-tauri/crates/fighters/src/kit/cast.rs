//! An ability of the sheet as one the simulator casts.

use combat::{Aim, Channeled, Delivery, Packet, PacketEffect, Shape};
use gamedata::kit::{Ability, ControlKind, Kit, Mechanic, Slot, Target, Timing, When};

use super::keys::Key;
use super::{
    allies, aura, beside, boost, changed, charge, chosen, control, cooldown, extends, heals, hits, kept, leap,
    mechanics, price, ramps, rank, refunds, shared, shove, slot, theft, whom,
};
use crate::around;
use crate::context::Ctx;
use crate::formula::{number, scaled};
use crate::guess;

pub(crate) fn ability(ctx: &Ctx, kit: &Kit, key: &Key) -> combat::Ability {
    let formed = chosen::sheet(ctx, kit, key.sheet).unwrap_or(key.sheet);
    let key = &Key { sheet: formed, ..*key };
    charged(ctx, kit, key, charge::usual(ctx, key.sheet, key.rank))
}

/// The key, held as `held` says when it is held at all.
pub(super) fn charged(ctx: &Ctx, kit: &Kit, key: &Key, held: Option<Ability>) -> combat::Ability {
    let reaching = rank::reaching(held.as_ref().unwrap_or(key.sheet), key.rank);
    let key = &Key { sheet: &reaching, ..*key };
    let (sheet, rank) = (key.sheet, key.rank);
    let from = format!("{:?}", key.slot);
    let way = way(ctx, kit, key);
    // Suppression is kept up by the one channeling: interrupting it lets the target go.
    let suppresses = sheet.controls.iter().any(|c| c.kind == ControlKind::Suppress && !c.conditional);
    let mut out = combat::Ability {
        mana_cost: price::reserve(sheet, rank),
        cast_time: seconds(ctx, key),
        held: charge::unseen(held.as_ref()),
        channeled: sheet.channel.map_or_else(Default::default, |channel| Channeled {
            after: channel.after.unwrap_or(0.0),
            stands: !channel.walks,
            breaks: channel.breaks,
            tethers: suppresses && channel.breaks,
            at_end: channel.at_end,
        }),
        rooted: charge::rooted(held.as_ref()),
        range: reach(sheet),
        projectile_speed: sheet.missile_speed.unwrap_or(0.0),
        aimed: sheet.aimed,
        width: sheet.width.unwrap_or(0.0),
        lands_after: sheet.lands_after.unwrap_or(0.0),
        resets_attack: boost::resets(&sheet.states),
        needs: shared::needed(sheet),
        theft: theft::offered(kit, key.slot),
        life_steal: heals::life_steal(sheet),
        ..Default::default()
    };
    leap::put(ctx, &from, &kit.attack, sheet, &mut out);
    cooldown::set(ctx, kit, key, &way, &mut out);
    let mut gifts: Vec<whom::Gift> = Vec::new();
    let mut lent: Vec<Packet> = Vec::new();

    for (hit, share) in hits::counting(ctx, &from, &sheet.hits, rank) {
        let own = allies::lend(ctx, sheet, hit, &way, share, &mut lent);
        if !own || stays(hit, &way) || aura::apart(ctx, sheet, hit).is_some() || shared::waits(hit) {
            continue;
        }
        if hit.on_hit && matches!(hit.timing, Timing::Instant | Timing::Over(_) | Timing::Every { .. }) {
            out.on_hit = out.on_hit.max(1.0);
        }
        let again = kept::dealt_again(ctx, hit, rank);
        let packet = again.unwrap_or_else(|| hits::packet(ctx, hit, &way, share));
        if packet.aim == Aim::Caster {
            gifts.push((sheet.whom(&hit.source), packet));
        } else {
            out.packets.push(packet);
        }
    }
    control::held(ctx, &from, &sheet.controls, rank).join(&mut out);
    out.packets.extend(shove::thrown(&sheet.controls, shove::drag(sheet)));
    gifts.extend(boost::gifts(ctx, &from, key, &way));
    gifts.extend(allies::screen(sheet, &way));
    gifts.extend(allies::rescue(ctx, kit, sheet, rank, &mut out));
    out.packets.extend(whom::settle(ctx, &from, gifts));
    // What is lost asleep comes with the sleep, which its later part brings.
    let on_hit = sheet.shreds.iter().filter(|_| !mechanics::sleeps_later(kit, key.slot));
    let mut shreds: Vec<Packet> = on_hit.flat_map(|shred| boost::shred(ctx, shred, rank, Aim::Enemy)).collect();
    if changed::swaps(kit, key.slot) {
        // It comes with one of the two forms: with every other use of the key.
        shreds.iter_mut().for_each(|p| p.amount = scaled(std::mem::take(&mut p.amount), changed::share(kit)));
    }
    out.packets.extend(shreds);
    out.packets.extend(refunds::of_each_use(ctx, key));
    if key.main {
        for mechanic in &kit.mechanics {
            slot::extend(ctx, kit, key, mechanic, &way, &mut out);
        }
    }
    ramps::strengthen(ctx, kit, key, &mut out);
    extends::stretch(ctx, kit, key.slot, &mut out.packets);
    heals::after_resistances(sheet, &mut out.packets);
    heals::replaced_attack(sheet, &mut out.packets);
    shared::leave(sheet, &mut out);
    out.shape = shape(sheet, &out, mechanics::comes_back(kit, key.slot));
    if sheet.either {
        whom::one_use(ctx, &from, &mut out);
    }
    around::pressed(&mut out, sheet.target == Target::Line);
    allies::hand_over(&mut out, lent);
    out.packets.extend(price::health(ctx, kit, sheet, &way));
    price::upkeep(ctx, sheet, rank, &way, &mut out);
    out
}

/// On attacks for good, not for as long as something lasts: the passive half of an ability. What
/// the attacks it empowers do beside it takes the place of their damage.
pub(crate) fn stays(hit: &gamedata::kit::Hit, way: &hits::Way) -> bool {
    let of_the_empowered = way.attacks.is_some() && hit.replaces_attack;
    hit.timing == Timing::PerAttack && way.given.is_none() && !of_the_empowered
}

/// How the hits of a key arrive, from the rest of its sheet and the mechanics that speak of it.
pub(crate) fn way(ctx: &Ctx, kit: &Kit, key: &Key) -> hits::Way {
    let (sheet, rank) = (key.sheet, key.rank);
    let mut given: Option<f64> = None;
    let mut longer = |more: Option<f64>| {
        if let Some(more) = more.filter(|more| *more > 0.0) {
            given = Some(given.map_or(more, |known| known.max(more)));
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
            Mechanic::Stored { max: Some(max), .. } | Mechanic::Stacking { max, .. } => {
                stacks = (f64::from(*max) * guess::STACKS_HELD).max(1.0);
            }
            _ => {}
        }
    }
    let attacks = sheet.empowered.map(|empowered| f64::from(empowered.attacks));
    let waiting = sheet.empowered.and_then(|empowered| empowered.seconds);
    let seconds = given.into_iter().chain(waiting).reduce(f64::max);
    let seconds = seconds.or_else(|| cooldown::outlasts_fight(sheet, rank).then_some(guess::WHOLE_FIGHT));
    hits::Way { rank, seconds, given, attacks, stacks }
}

/// Seconds the champion stands still for it.
pub(super) fn seconds(ctx: &Ctx, key: &Key) -> f64 {
    if waits_for_an_attack(key.sheet) {
        return 0.0;
    }
    let quicker = key.sheet.quicker_cast.as_ref().map(|by| number(ctx, by, key.rank).max(0.0));
    quicker.unwrap_or(key.sheet.cast_time)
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

fn shape(sheet: &Ability, cast: &combat::Ability, comes_back: bool) -> Shape {
    // What waits for an attack lands on whom that attack is for, and so does what it holds.
    let on_attacks =
        |packet: &Packet| matches!(packet.delivery, Delivery::NextAttacks { .. } | Delivery::OnAttacks { .. });
    let harms = |packet: &Packet| {
        matches!(packet.effect, PacketEffect::Damage(_)) && packet.aim == Aim::Enemy && !on_attacks(packet)
    };
    // Around the champion, or on its attacks; what comes back to whoever was around is on them all.
    let around = comes_back && !cast.packets.iter().any(on_attacks);
    if sheet.target == Target::SelfCast && !around && !cast.packets.iter().any(harms) {
        return Shape::Single;
    }
    if beside::everywhere(sheet) {
        return Shape::Everyone;
    }
    targets(sheet.target).map_or(Shape::Single, |targets| Shape::Area { targets })
}

/// Enemies reached at once by what is aimed that way, when it is more than one.
pub(super) fn targets(target: Target) -> Option<f64> {
    match target {
        Target::Single | Target::Ally => None,
        Target::SelfCast | Target::Area => Some(guess::AREA_TARGETS),
        Target::Line => Some(guess::LINE_TARGETS),
        Target::Cone => Some(guess::CONE_TARGETS),
    }
}
