//! What a champion keeps of each enemy it took down for the first time in the match.

use combat::{Aim, BoostStat, Effect, Event, PacketEffect, Scope, Stat, Term};

use crate::context::Ctx;
use crate::guess;
use crate::kit::{boost, hits};

pub(super) fn effects(ctx: &Ctx, share: f64, most: u8) -> Vec<Effect> {
    // Each takedown is of any of them, so the later ones are more often of one already counted.
    let takedowns = guess::TAKEDOWNS_PER_MINUTE * ctx.who.minute;
    let missed = (1.0 - 1.0 / f64::from(most.max(1))).powf(takedowns);
    let trophies = f64::from(most) * (1.0 - missed);
    let term = Term {
        coef: trophies * trophies * share,
        stat: Stat::AttackDamage,
        scope: Scope::Bonus,
        target: false,
        times: None,
    };
    let amount = combat::Formula { terms: vec![term], ..Default::default() };
    let raised = PacketEffect::Boost { stat: BoostStat::AttackDamage, seconds: guess::WHOLE_FIGHT };
    let opening = Event::Cast(ctx.who.casts.own());
    hits::whenever(opening, guess::WHOLE_FIGHT, vec![boost::packet(raised, amount, Aim::Caster)]).into_iter().collect()
}
