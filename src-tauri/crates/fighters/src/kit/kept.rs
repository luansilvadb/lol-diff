//! Damage a champion keeps and turns into a shield.

use combat::{Aim, PacketEffect};
use gamedata::kit::{Factor, Formula, Mechanic, Stat, StatRef, Term};

use super::boost;
use super::keys::Key;
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};

/// `share` of the damage taken, for which the health it is missing stands.
fn of_what_was_lost(ctx: &Ctx, share: f64, rank: u8) -> combat::Formula {
    let lost = StatRef { stat: Stat::MissingHealth, scope: Default::default(), target: false };
    let term = Term { coef: vec![share], level: Vec::new(), factors: vec![Factor::Stat(lost)] };
    lower(ctx, &Formula { terms: vec![term], ..Default::default() }, rank)
}

pub(super) fn put(ctx: &Ctx, from: &str, key: &Key, mechanic: &Mechanic, out: &mut combat::Ability) {
    let rank = key.rank;
    let mut shield = |kept: combat::Formula, seconds: f64| {
        out.packets.push(boost::packet(PacketEffect::Shield { seconds, magic_only: false }, kept, Aim::Caster));
    };
    match mechanic {
        Mechanic::KeepsDamage { share, max, seconds, healed, .. } => {
            let mut kept = of_what_was_lost(ctx, number(ctx, share, rank), rank);
            kept.ceiling = max.as_ref().map(|max| number(ctx, max, rank));
            shield(kept, *seconds);
            if healed.is_some() {
                ctx.note(|| LeftOut::new(from, "what it kept, as health", Why::OutsideFights, 0.0));
            }
        }
        Mechanic::Banks { dealt, taken, least, most, seconds, healed, .. } => {
            // An even fight deals about as much as it takes.
            ctx.note(|| LeftOut::new(from, "the damage dealt that it keeps", Why::Guessed, 0.0));
            let share = number(ctx, dealt, rank) + number(ctx, taken, rank);
            let mut kept = of_what_was_lost(ctx, share, rank);
            (kept.floor, kept.ceiling) = (Some(number(ctx, least, rank)), Some(number(ctx, most, rank)));
            let back = scaled(kept.clone(), number(ctx, healed, rank) * guess::SHIELD_LEFT);
            shield(kept, *seconds);
            out.packets.push(boost::packet(PacketEffect::Heal, back, Aim::Caster));
        }
        _ => {}
    }
}
