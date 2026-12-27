//! The champion's own movement: a way in is distance closed, a way out is distance won.

use combat::{Aim, BoostStat, Effect, Event, Formula, PacketEffect, Scope, Stat, Tag, Tuning};
use gamedata::kit::{Ability, Attack, Leap, LeapTo, Trigger};

use super::{boost, hits};
use crate::context::Ctx;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// Puts the movement of `sheet` into `out`, whose range is how far the whole ability reaches.
pub(super) fn put(ctx: &Ctx, from: &str, attack: &Attack, sheet: &Ability, out: &mut combat::Ability) {
    let reach = out.range;
    let Some(leap) = sheet.dash else { return };
    if leap.to == LeapTo::Ally && ctx.who.alone {
        ctx.note(|| LeftOut::new(from, "a dash to an ally", Why::NoAlly, leap.distance.unwrap_or(0.0)));
        return;
    }
    let given = leap.distance.filter(|distance| *distance > 0.0);
    if given.is_none() {
        ctx.note(|| LeftOut::new(from, "how far the dash goes", Why::Guessed, guess::DASH));
    }
    let distance = given.unwrap_or(guess::DASH).min(guess::FAR);
    // A blink to a friend ends where the fight is: a way in if it hurts there, and never a way out.
    let joins = leap.to == LeapTo::Ally && leap.blink;
    if joins && !sheet.hits.iter().any(|hit| crate::words::damage(hit.kind).is_some()) {
        return;
    }
    // With a friend to go to, a dash to one is a way out: it reaches no enemy.
    if !joins && matches!(leap.to, LeapTo::Away | LeapTo::Ally) {
        let far = combat::Formula::flat(distance);
        out.packets.push(boost::packet(PacketEffect::Retreat, far, Aim::Caster));
        return;
    }
    // Whoever shoots stops at its own distance, which the simulator adds too: onto an enemy it may
    // not leap from farther than the ability reaches.
    let onto_a_target = leap.to == LeapTo::Enemy && attack.ranged && reach > 0.0;
    let most = if onto_a_target { (reach + guess::BODIES - attack.range).max(0.0) } else { distance };
    out.dash = distance.min(most);
    out.dash_needs_enemy = leap.to == LeapTo::Enemy;
    // The sheet's range is where the champion ends up; the simulator adds the dash by itself.
    out.range = (reach - distance).max(0.0);
}

/// Movement that comes with each attack or cast, with no key for it.
pub(super) fn with_each(ctx: &Ctx, from: &str, leap: &Leap, needs: Option<Tag>) -> Option<Effect> {
    let (Some(with), Some(distance)) = (leap.with, leap.distance) else {
        ctx.note(|| LeftOut::new(from, "a dash no key makes", Why::NoWord, leap.distance.unwrap_or(0.0)));
        return None;
    };
    if needs.is_some() {
        // The attack itself starts from farther on whoever is in that state, and takes the champion
        // there; no sooner than it can attack again.
        let stats = ctx.stats();
        let dash = (distance - stats.attack_range).max(0.0);
        let cooldown = (1.0 + stats.ability_haste / 100.0) / stats.attack_speed.max(0.2);
        let range = distance - dash;
        let does = combat::Ability { dash, dash_needs_enemy: true, range, cooldown, needs, ..Default::default() };
        return Some(Effect::Triggered { on: Event::Every, when: Vec::new(), does: Box::new(does) });
    }
    if with != Trigger::Attack {
        let on = Event::Cast(crate::words::counted(&ctx.who.casts, &[with]).abilities);
        let does = combat::Ability { dash: distance, range: guess::FAR, ..Default::default() };
        return Some(Effect::Triggered { on, when: Vec::new(), does: Box::new(does) });
    }
    let stats = ctx.stats();
    let boots = ((stats.move_speed - stats.base_move_speed) / guess::BEST_BOOTS).clamp(0.0, 1.0);
    let distance = leap.barefoot.map_or(distance, |bare| bare + (distance - bare) * boots);
    // Whoever fights from afar backs off at a share of its speed, having to stop for each attack. This
    // one moves by attacking: its speed is what makes that share as much ground as the dashes cover.
    let speed = Formula::default().plus(Stat::AttackSpeed, Scope::Total, distance / Tuning::default().kite_speed).plus(
        Stat::MoveSpeed,
        Scope::Total,
        -1.0,
    );
    let seconds = 1.0 / stats.attack_speed.max(0.2);
    let moves = PacketEffect::Boost { stat: BoostStat::FlatMoveSpeed, seconds };
    hits::whenever(Event::Counted(combat::Counted::ATTACKS), 0.0, vec![boost::packet(moves, speed, Aim::Caster)])
}
