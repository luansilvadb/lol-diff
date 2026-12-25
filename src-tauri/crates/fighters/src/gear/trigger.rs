//! When a piece goes off, and everything it then does put into one triggered effect.

use combat::{Ability, Condition, Delivery, Effect, Event, PacketEffect};
use gamedata::gear::{Effect as Does, Piece, Trigger};

use super::aims::How;
use super::carry::carry;
use super::event::{event, never};
use super::wait::{hasted, wait};
use super::{keep, lent_hits, shared, single, size, stacking};
use crate::around;
use crate::context::Ctx;
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// The effects of the pieces of one name that something sets off.
pub(super) fn effects(ctx: &Ctx, pieces: &[&Piece]) -> Vec<Effect> {
    let mut out = stacking::effects(ctx, pieces);
    let mut done = vec![false; pieces.len()];
    for (n, piece) in pieces.iter().enumerate() {
        if done[n] || !keep::holds(ctx, piece) || told_twice(piece, pieces) {
            continue;
        }
        let Some(on) = event(ctx, piece) else {
            ctx.note(|| {
                LeftOut::new(
                    &piece.name,
                    format!("{:?}", piece.trigger),
                    Why::OutsideFights,
                    size::of_piece(ctx, piece),
                )
            });
            continue;
        };
        if never(on) {
            continue;
        }
        // Those the same thing sets off act at once, and share the wait.
        let together = |other: &Piece| {
            other.trigger == piece.trigger
                && other.conditions == piece.conditions
                && other.cooldown == piece.cooldown
                && other.shared == piece.shared
        };
        let mut does = Ability {
            cooldown: hasted(ctx, piece, pieces),
            range: piece.range.unwrap_or(guess::FAR),
            shared: shared::rule(ctx, pieces.iter().copied().skip(n).filter(|other| together(other))),
            ..Default::default()
        };
        // What lands later waits by itself: the rest does not.
        let mut later = does.clone();
        for (m, other) in pieces.iter().enumerate().skip(n) {
            if done[m] || !together(other) {
                continue;
            }
            done[m] = true;
            out.extend(lent_hits::effects(ctx, other, on, &keep::live(&piece.conditions), does.cooldown));
            for effect in keep::chosen(ctx, other) {
                match single::effect(ctx, other, &effect, does.cooldown) {
                    Some(special) => out.extend(special),
                    None => {
                        let (how, late) = (How::of(ctx, other), matches!(*effect, Does::Delayed { .. }));
                        let out = if late { &mut later } else { &mut does };
                        carry(ctx, &effect, &how, out);
                        how.spread(out);
                    }
                }
            }
        }
        let mut when = keep::live(&piece.conditions);
        // It has no count of its own there: the first one waits as long as the hits take.
        let (hits, apart) = match piece.trigger {
            Trigger::NthHit { hits, .. } => (hits, guess::BETWEEN_HITS),
            Trigger::NthAttack { every } => (every, 1.0 / ctx.stats().attack_speed.max(0.2)),
            _ => (1, 0.0),
        };
        if hits > 1 {
            when.push(Condition::AfterSeconds(apart * (f64::from(hits) - 1.0)));
        }
        for mut does in [does, later].into_iter().filter(|does| !nothing(does)) {
            around::set_off(&mut does, piece.range.is_some());
            out.extend(ready_from_the_start(on, &does));
            out.push(Effect::Triggered { on, when: when.clone(), does: Box::new(does) });
        }
    }
    out
}

/// The same thing on the same wait, which a deadly blow sets off as well as something that comes
/// sooner: only the one that comes sooner is kept, or it would work twice.
fn told_twice(piece: &Piece, pieces: &[&Piece]) -> bool {
    let twin = |other: &&&Piece| {
        other.trigger != Trigger::Lethal && other.effects == piece.effects && other.cooldown == piece.cooldown
    };
    piece.trigger == Trigger::Lethal && piece.cooldown.is_some() && pieces.iter().any(|other| twin(&other))
}

/// A fighter walks into a fight with its Energized attack ready.
fn ready_from_the_start(on: Event, does: &Ability) -> Option<Effect> {
    let first = |packet: &combat::Packet| {
        let hurts = matches!(packet.effect, PacketEffect::Damage(_));
        hurts.then(|| combat::Packet { delivery: Delivery::NextAttacks { attacks: 1.0 }, ..packet.clone() })
    };
    let packets: Vec<_> = does.packets.iter().filter_map(first).collect();
    if !matches!(on, Event::Energized { .. }) || packets.is_empty() {
        return None;
    }
    // What lands with it, instead of waiting for the attack, waits for someone in reach.
    let range = if does.on_hit > 0.0 { 0.0 } else { guess::FAR };
    let does = Ability { packets, range, on_hit: does.on_hit, ..Default::default() };
    Some(Effect::Triggered { on: Event::Start, when: Vec::new(), does: Box::new(does) })
}

pub(super) fn nothing(does: &Ability) -> bool {
    does.packets.is_empty()
        && does.controls.is_empty()
        && does.slows.is_empty()
        && does.dash == 0.0
        && does.on_hit == 0.0
        && !does.resets_attack
}

/// Everything one press does.
pub(super) fn pressed(ctx: &Ctx, pieces: &[&Piece]) -> Ability {
    let mut out = Ability { shared: shared::rule(ctx, pieces.iter().copied()), ..Default::default() };
    for piece in pieces.iter().filter(|piece| keep::holds(ctx, piece)) {
        let how = How::of(ctx, piece);
        out.cooldown = out.cooldown.max(wait(ctx, piece, pieces));
        // Help that opens around the owner is put nowhere: its radius says who it reaches.
        let around = piece.radius.filter(|_| how.helped_within.is_none());
        out.range = out.range.max(piece.range.or(around).unwrap_or(0.0));
        for effect in piece.effects.iter().filter(|effect| !single::is_pressed(effect)) {
            carry(ctx, effect, &how, &mut out);
        }
        how.spread(&mut out);
    }
    if out.cooldown <= 0.0 {
        out.cooldown = guess::WHOLE_FIGHT;
    }
    out
}
