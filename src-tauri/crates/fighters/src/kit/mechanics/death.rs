//! What a champion does about its own death: coming back, and going on after it.

use combat::{Effect, Rule};
use gamedata::kit::Mechanic;

use crate::context::Ctx;
use crate::kit::hits;

pub(super) fn second_life(exposed: bool, health_share: f64, delay: f64, cooldown: f64) -> Effect {
    if exposed {
        Effect::Rule(Rule::Hatch { health_share, delay, cooldown })
    } else {
        Effect::Revive { health_share, delay, cooldown }
    }
}

pub(super) fn effects(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::PastDeath { seconds, casts, attacks, hits: dealt, attack_speed } = mechanic else {
        return Vec::new();
    };
    let (seconds, casts, attacks, attack_speed) = (*seconds, *casts, *attacks, *attack_speed);
    let hits = hits::strikes(ctx, dealt, rank, 1.0);
    vec![Effect::Rule(Rule::PastDeath { seconds, casts, attacks, hits, attack_speed })]
}
