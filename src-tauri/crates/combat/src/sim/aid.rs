//! Heals, shields, boosts and states an ability gives to its caster or to allies.

use super::constants::MAX_SIDE;
use super::inbox::Grant;
use super::ledger::{Deed, Ledger};
use super::step::Step;
use crate::input::AllyPick;
use crate::model::cast::{Aid, Cast};
use crate::outcome::Source;

/// `dealt` is the damage this very use sent out, which some heals are a share of.
pub(crate) fn give<L: Ledger>(step: &mut Step<L>, i: usize, cast: &Cast, uses: f64, dealt: f64) {
    if !cast.self_aid.is_empty() {
        grant(step, i, i, (&cast.self_aid, cast.source), uses, dealt);
    }
    let Some(pick) = cast.pick else {
        return;
    };
    let team = step.roster.team(step.roster.side(i));
    if pick == AllyPick::All {
        for j in team {
            grant(step, i, j, (&cast.ally_aid, cast.source), uses, dealt);
        }
        return;
    }
    let mut weights = [0.0; MAX_SIDE];
    let (mut total, mut others) = (0.0, 0.0);
    for (slot, j) in weights.iter_mut().zip(team.clone()) {
        let view = &step.view[j];
        if j == i {
            continue;
        }
        let threat = step.roster.units[j].threat.iter().sum::<f64>() + 1.0;
        let liking = match pick {
            AllyPick::Strongest => (threat / 100.0).powi(2),
            AllyPick::Weakest => (100.0 / threat).powi(2),
            AllyPick::Neediest | AllyPick::All => (0.05 + view.missing).powi(4),
        };
        *slot = liking * view.weight;
        total += *slot;
        others += view.weight;
    }
    // The caster takes what there is no ally to take.
    let presence = if total > 0.0 { others.min(1.0) } else { 0.0 };
    if presence > 0.0 {
        for (weight, j) in weights.iter().zip(team) {
            let part = uses * presence * weight / total;
            if part > 0.0 {
                grant(
                    step,
                    i,
                    j,
                    (&cast.ally_aid, cast.source),
                    part,
                    dealt * part / uses,
                );
            }
        }
    }
    let kept = 1.0 - presence;
    if kept > 0.0 {
        grant(
            step,
            i,
            i,
            (&cast.ally_aid, cast.source),
            uses * kept,
            dealt * kept,
        );
    }
}

/// `source` is the ability giving the aid.
fn grant<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    to: usize,
    given: (&Aid, u8),
    uses: f64,
    dealt: f64,
) {
    let (aid, source) = given;
    let view = &step.view[i];
    let live = view.live();
    let power = (1.0 + step.roster.units[i].stats.heal_shield_power + view.bonus.heal_shield_power)
        * view.out;
    let missing = step.view[to].missing;
    let local = step.roster.local(i);
    let by = Source::Ability(usize::from(source));
    let inbox = &mut step.inbox[to];
    if let Some(heal) = &aid.heal {
        let amount = heal.on(heal.user(&live), to, missing) * uses + heal.of_dealt * dealt;
        inbox.heal[local] += amount * power;
        if L::ACTIVE {
            step.ledger.add(i, by, Deed::Aid, amount * power);
        }
    }
    for (amount, seconds, magic_only) in &aid.shields {
        let value = amount.on(amount.user(&live), to, missing) * uses * power;
        if L::ACTIVE {
            step.ledger.add(i, by, Deed::Aid, value);
        }
        if *magic_only {
            inbox.ward[local] += value;
            inbox.ward_weight += value * seconds;
        } else {
            inbox.shield[local] += value;
            inbox.shield_weight += value * seconds;
        }
    }
    for &id in &aid.mods {
        let value = &step.roster.mods[usize::from(id)].value;
        let size = value.on(value.user(&live), to, missing);
        step.grants.push(Grant::Mod {
            to,
            id,
            size,
            times: uses,
        });
    }
    for &(kind, seconds) in &aid.states {
        step.grants.push(Grant::State {
            to,
            kind: kind as usize,
            seconds,
            times: uses,
        });
    }
}
