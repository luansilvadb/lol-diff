//! Damage a champion keeps: it turns into a shield, or is dealt once more.

use combat::{Aim, BoostStat, Condition, Effect, Event, Packet, PacketEffect};
use gamedata::kit::{Factor, Formula, Hit, Mechanic, Stat, StatRef, Term, Timing};

use super::boost;
use super::keys::Key;
use super::mechanics::of_what_was_dealt;
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::shield;
use crate::words;

/// A share of all the damage dealt for a while, dealt again at the end of it: that much more damage
/// meanwhile.
pub(super) fn dealt_again(ctx: &Ctx, hit: &Hit, rank: u8) -> Option<Packet> {
    let Timing::Over(seconds) = &hit.timing else { return None };
    if words::damage(hit.kind).is_none() || !of_what_was_dealt(&hit.formula) {
        return None;
    }
    let dealt = lower(ctx, &hit.formula, rank).terms;
    let share = dealt.iter().filter(|term| term.stat == combat::Stat::DamageDealt).map(|term| term.coef).sum();
    let effect = PacketEffect::Boost { stat: BoostStat::Damage, seconds: number(ctx, seconds, rank) };
    Some(boost::packet(effect, combat::Formula::flat(share), Aim::Caster))
}

/// `share` of the damage taken, for which the health it is missing stands.
fn of_what_was_lost(ctx: &Ctx, share: f64, rank: u8) -> combat::Formula {
    let lost = StatRef { stat: Stat::MissingHealth, scope: Default::default(), target: false };
    let term = Term { coef: vec![share], level: Vec::new(), factors: vec![Factor::Stat(lost)] };
    lower(ctx, &Formula { terms: vec![term], ..Default::default() }, rank)
}

/// What it keeps on top of that with a crowd around, when the key is pressed.
pub(super) fn more(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::KeepsMore { slot, share, within, seconds } = mechanic else { return Vec::new() };
    let effect = PacketEffect::Shield { seconds: shield::seconds(*seconds, true), magic_only: false };
    let kept = boost::packet(effect, of_what_was_lost(ctx, number(ctx, share, rank), rank), Aim::Caster);
    let does = combat::Ability { packets: vec![kept], ..Default::default() };
    let (on, when) = (Event::Cast(ctx.who.casts.of(*slot)), vec![Condition::Surrounded(*within)]);
    vec![Effect::Triggered { on, when, does: Box::new(does) }]
}

pub(super) fn put(ctx: &Ctx, from: &str, key: &Key, mechanic: &Mechanic, out: &mut combat::Ability) {
    let rank = key.rank;
    // Grit and the like never stand whole.
    let mut shield = |kept: combat::Formula, seconds: f64| {
        let effect = PacketEffect::Shield { seconds: shield::seconds(seconds, true), magic_only: false };
        out.packets.push(boost::packet(effect, kept, Aim::Caster));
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
