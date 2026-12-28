//! What a champion's sheet adds to its stats before any fight: bonuses with no end, stacks kept
//! over the match, and its own critical strikes.

use gamedata::gear::GearStat;
use gamedata::kit::{Ability, Factor, Formula, HitKind, Kit, Mechanic, Slot, Stat, Timing, Trigger, When};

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
            even: false,
        }),
        _ => None,
    });
    CritRule { even: evens(kit), ..rule.unwrap_or_default() }
}

/// The passive gives every attack a damage that itself reads the chance to crit, so a critical
/// strike lands no more than any other attack.
fn evens(kit: &Kit) -> bool {
    let reads = |factor: &Factor| matches!(factor, Factor::Stat(of) if of.stat == Stat::CritChance);
    let mut passive = kit.abilities.iter().filter(|sheet| sheet.slot == Slot::P).flat_map(|sheet| &sheet.hits);
    passive.any(|hit| {
        let every = hit.replaces_attack && hit.timing == Timing::PerAttack && hit.when == When::Always;
        every && hit.formula.terms.iter().any(|term| term.factors.iter().any(reads))
    })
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
            out.extend(words::lasting(raised.stat).map(|to| add(to, &raised.amount, key.rank, 1.0)));
        }
    }
    for sheet in passive {
        let rank = ctx.who.rank(sheet.slot);
        let lasting = |b: &&gamedata::kit::Boost| b.duration.is_none() && !b.conditional && !b.ally;
        for raised in sheet.boosts.iter().filter(lasting) {
            out.extend(words::lasting(raised.stat).map(|to| add(to, &raised.amount, rank, 1.0)));
        }
        for hit in sheet.hits.iter().filter(|hit| hit.kind == HitKind::Heal && hit.when == When::Always) {
            if let Timing::Every { interval, .. } = hit.timing {
                out.push(add(GearStat::HealthPerSecond, &hit.formula, rank, 1.0 / interval.max(0.1)));
            }
        }
    }
    for mechanic in &kit.mechanics {
        of_mechanic(ctx, kit, mechanic, &mut out);
    }
    out
}

/// `to` grows by `times` what `amount` says at `rank`.
fn add(to: GearStat, amount: &Formula, rank: u8, times: f64) -> Rule<'_> {
    Rule { to, how: How::Add { amount, rank, times, cap: None } }
}

/// What a mechanic gives all along: its share of the damage as healing, or a bonus for each stack
/// and for the form fought in.
fn of_mechanic<'a>(ctx: &Ctx, kit: &'a Kit, mechanic: &'a Mechanic, out: &mut Vec<Rule<'a>>) {
    let rank = rank::of(ctx.who, kit, mechanic);
    let mut farmed = false;
    let (boosts, times) = match mechanic {
        // The share may itself follow a stat, as critical chance.
        Mechanic::Drain { slot: None, on, share, .. } if !super::heals::abilities_only(on) => {
            let from_attacks = matches!(on.as_slice(), [Trigger::Attack]);
            let to = if from_attacks { GearStat::LifeSteal } else { GearStat::Omnivamp };
            return out.push(add(to, share, rank.max(1), 1.0));
        }
        Mechanic::Counter { name, boosts, .. } => {
            // Those a key farms are counted with the stats (`How::Farmed`).
            farmed = ctx.who.stacks.farms(name);
            (boosts, ctx.who.stacks.still(name).unwrap_or(0.0))
        }
        Mechanic::InForm { form: None, boosts, .. } => (boosts, changed::share(kit)),
        Mechanic::Transform { slot: None, boosts, .. } if changed::into(ctx.who, kit).is_some() => (boosts, 1.0),
        _ => return,
    };
    for raised in boosts.iter().filter(|_| rank > 0 && (times > 0.0 || farmed)) {
        match words::lasting(raised.stat) {
            Some(to) if farmed => out.push(Rule { to, how: How::Farmed { amount: &raised.amount, rank } }),
            Some(to) => out.push(add(to, &raised.amount, rank, times)),
            None => ctx.note(|| LeftOut::new("P", format!("{:?} per stack", raised.stat), Why::NoWord, times)),
        }
    }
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
