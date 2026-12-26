//! What a champion's sheet adds to its stats before any fight: bonuses with no end, stacks kept
//! over the match, and its own critical strikes.

use gamedata::gear::GearStat;
use gamedata::kit::{Ability, HitKind, Kit, Mechanic, Timing, Trigger, When};

use super::mechanics::of_what_was_dealt;
use super::{changed, for_good, keys::Key, rank};
use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};
use crate::stats::{Bag, CritRule, How, Pace, Rule};
use crate::words;

pub(super) fn crit(kit: &Kit) -> CritRule {
    let rule = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::CritRule { chance, damage, excess_to_attack_damage, excess_to_life_steal } => Some(CritRule {
            chance: *chance,
            damage: *damage,
            // The sheet counts each percent of chance.
            excess_attack_damage: excess_to_attack_damage * 100.0,
            excess_life_steal: *excess_to_life_steal,
        }),
        _ => None,
    });
    rule.unwrap_or_default()
}

/// The attack speed the champion never goes past before a fight.
pub(super) fn pace(ctx: &Ctx, kit: &Kit) -> Option<Pace> {
    kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::SpeedCap { cap, excess_to_attack_damage } => {
            ctx.note(|| LeftOut::new("P", "the limit on attack speed gained in the fight", Why::NoWord, *cap));
            // The sheet counts each percent of speed.
            Some(Pace { cap: *cap, excess_attack_damage: excess_to_attack_damage * 100.0 })
        }
        _ => None,
    })
}

/// Bonuses that never end, of the passive sheets and the passive half of the keys, and those of
/// each stack kept over the match.
pub(super) fn rules<'a>(ctx: &Ctx, kit: &'a Kit, passive: &[&'a Ability], keys: &[Key<'a>]) -> Vec<Rule<'a>> {
    let mut out = Vec::new();
    for key in keys {
        let sheet = key.sheet;
        for raised in sheet.boosts.iter().filter(|raised| for_good::stays(sheet, raised) && for_good::is_stat(raised)) {
            let how = How::Add { amount: &raised.amount, rank: key.rank, times: 1.0, cap: None };
            out.extend(words::lasting(raised.stat).map(|to| Rule { to, how }));
        }
    }
    for sheet in passive {
        let rank = ctx.who.rank(sheet.slot);
        let lasting = |b: &&gamedata::kit::Boost| b.duration.is_none() && !b.conditional && !b.ally;
        for raised in sheet.boosts.iter().filter(lasting) {
            if let Some(to) = words::lasting(raised.stat) {
                out.push(Rule { to, how: How::Add { amount: &raised.amount, rank, times: 1.0, cap: None } });
            }
        }
        for hit in sheet.hits.iter().filter(|hit| hit.kind == HitKind::Heal && hit.when == When::Always) {
            if let Timing::Every { interval, .. } = hit.timing {
                let how = How::Add { amount: &hit.formula, rank, times: 1.0 / interval.max(0.1), cap: None };
                out.push(Rule { to: GearStat::HealthPerSecond, how });
            }
        }
    }
    for mechanic in &kit.mechanics {
        let rank = rank::of(ctx.who, kit, mechanic);
        let (boosts, times) = match mechanic {
            // The share may itself follow a stat, as critical chance.
            Mechanic::Drain { slot: None, on, share, .. } => {
                let from_attacks = matches!(on.as_slice(), [Trigger::Attack]);
                let to = if from_attacks { GearStat::LifeSteal } else { GearStat::Omnivamp };
                out.push(Rule { to, how: How::Add { amount: share, rank: rank.max(1), times: 1.0, cap: None } });
                continue;
            }
            Mechanic::Counter { name, boosts, .. } => (boosts, ctx.who.count(name).unwrap_or(0.0)),
            Mechanic::InForm { form: None, boosts, .. } => (boosts, changed::share(kit)),
            Mechanic::Transform { slot: None, boosts, .. } if changed::into(ctx.who, kit).is_some() => (boosts, 1.0),
            _ => continue,
        };
        for raised in boosts.iter().filter(|_| rank > 0 && times > 0.0) {
            match words::lasting(raised.stat) {
                Some(to) => out.push(Rule { to, how: How::Add { amount: &raised.amount, rank, times, cap: None } }),
                None => ctx.note(|| LeftOut::new("P", format!("{:?} per stack", raised.stat), Why::NoWord, times)),
            }
        }
    }
    out
}

/// Healing that is a share of the damage dealt.
pub(super) fn drains(passive: &[&Ability]) -> Bag {
    let mut bag = Bag::default();
    for hit in passive.iter().flat_map(|sheet| &sheet.hits) {
        if hit.kind == HitKind::Heal && hit.when == When::Always && of_what_was_dealt(&hit.formula) {
            let share: f64 = hit.formula.terms.iter().filter_map(|term| term.coef.first()).sum();
            bag.add(GearStat::Omnivamp, share);
        }
    }
    bag
}
