//! A stronger version of a key, with one cooldown for all of them: which key a champion spends it
//! on goes with what it is building.

use combat::Effect;
use gamedata::kit::{Kit, Leaning, Mechanic, Trigger};

use super::{event, waiting, PASSIVE};
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::kit::{boost, hits};
use crate::left_out::{LeftOut, Why};

fn leaning(ctx: &Ctx) -> Leaning {
    let stats = ctx.stats();
    let (attack, power) = (stats.bonus_attack_damage, stats.ability_power);
    if power >= guess::CASTER_POWER && power > attack {
        Leaning::Magic
    } else if stats.health - stats.base_health >= guess::WALL_HEALTH && attack < guess::LITTLE_ATTACK {
        Leaning::Health
    } else {
        Leaning::Attack
    }
}

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::Awakens { leaning: wanted, slot, cooldown, hits: dealt, boosts } = mechanic else {
        return Vec::new();
    };
    if *wanted != leaning(ctx) {
        let left = || LeftOut::new(PASSIVE, format!("Awakens: {slot:?}, another is awakened"), Why::NoWord, 0.0);
        ctx.note(|| left().for_another_build(true));
        return Vec::new();
    }
    let counted = vec![Trigger::Cast(*slot)];
    let waits = Mechanic::OnCooldown {
        counted: counted.clone(),
        cooldown: cooldown.clone(),
        hits: dealt.clone(),
        controls: Vec::new(),
    };
    let mut out = waiting::effects(ctx, kit, &waits, rank);
    let raised = boosts.iter().filter_map(|raised| {
        let seconds = boost::seconds(ctx, raised.duration.as_ref(), rank, guess::LASTING_SECONDS);
        boost::timed(ctx, PASSIVE, raised, rank, seconds)
    });
    out.extend(hits::whenever(event(ctx, &counted), number(ctx, cooldown, rank), raised.collect()));
    out
}
