//! Blows beside the attack itself that apply on-hit effects once more.

use combat::{Effect, Rule};
use gamedata::kit::{Factor, Hit, HitKind, Scope, Stat, Trigger};

use crate::context::Ctx;
use crate::kit::cooldown;

/// Whether what an attack adds is another blow, dealt from the attack damage, and not merely damage
/// on hit.
pub(crate) fn is_a_blow(hit: &Hit) -> bool {
    let attack = |factors: &[Factor]| matches!(factors, [Factor::Stat(of)] if of.stat == Stat::AttackDamage && of.scope == Scope::Total && !of.target);
    hit.on_hit
        && !hit.replaces_attack
        && hit.kind == HitKind::Physical
        && hit.formula.terms.iter().any(|term| attack(&term.factors))
}

/// On-hit effects applied `share` more times for each attack: at most once more, as the simulator
/// takes it.
pub(crate) fn effect(share: f64) -> Option<Effect> {
    (share > 0.0).then(|| Effect::Rule(Rule::OnHitAgain { share: share.min(1.0) }))
}

/// The same for blows that every `every`th of `counted` deals: the simulator counts them by attack.
pub(super) fn from(ctx: &Ctx, hits: &[Hit], counted: &[Trigger], every: f64) -> Option<Effect> {
    let blows: f64 = hits.iter().filter(|hit| hit.on_hit).map(|hit| hit.count).sum();
    if blows <= 0.0 {
        return None;
    }
    let by_attacks = counted == [Trigger::Attack];
    let each = if by_attacks { 1.0 } else { cooldown::rate(ctx, counted) / ctx.stats().attack_speed.max(0.2) };
    effect((blows * each / every.max(1.0)).min(blows))
}
