//! Heals and shields an ability gives to its caster or to allies.

use super::constants::MAX_SIDE;
use super::turn::{Step, Turn};
use crate::input::AllyPick;
use crate::model::amount::Gained;
use crate::model::cast::{Aid, Cast};

pub(crate) fn give(step: &mut Step, turn: &Turn, cast: &Cast, uses: f64) {
    if !cast.self_aid.is_zero() {
        grant(step, turn, turn.i, &cast.self_aid, uses);
    }
    let Some(pick) = cast.pick else {
        return;
    };
    let team = step.roster.team(step.roster.side(turn.i));
    let mut weights = [0.0; MAX_SIDE];
    let (mut total, mut others) = (0.0, 0.0);
    for (slot, j) in weights.iter_mut().zip(team.clone()) {
        let view = &step.picture.view[j];
        if j == turn.i {
            continue;
        }
        let threat = step.roster.units[j].threat.iter().sum::<f64>() + 1.0;
        let liking = match pick {
            AllyPick::Strongest => (threat / 100.0).powi(4),
            AllyPick::Weakest => (100.0 / threat).powi(4),
            AllyPick::Neediest => (1.05 - view.share).powi(4),
        };
        *slot = liking * view.open;
        total += *slot;
        others += view.open;
    }
    // The caster takes what there is no ally to take.
    let presence = if total > 0.0 {
        f64::min(others, 1.0)
    } else {
        0.0
    };
    if presence > 0.0 {
        for (weight, j) in weights.iter().zip(team) {
            grant(
                step,
                turn,
                j,
                &cast.ally_aid,
                uses * presence * weight / total,
            );
        }
    }
    grant(step, turn, turn.i, &cast.ally_aid, uses * (1.0 - presence));
}

fn grant(step: &mut Step, turn: &Turn, to: usize, aid: &Aid, uses: f64) {
    let view = &step.picture.view[to];
    let unit = &step.roster.units[turn.i];
    let power =
        1.0 + unit.stats.heal_shield_power + step.picture.view[turn.i].bonus.heal_shield_power;
    let gained: Gained = turn.gained;
    let value = |amount: &crate::model::amount::Amount| {
        amount.resolve(&gained).on(view.max_health, view.health) * uses * power
    };
    let (heal, shield) = (value(&aid.heal), value(&aid.shield));
    let inbox = &mut step.inbox[to];
    inbox.heal[turn.local] += heal;
    inbox.shield[turn.local] += shield;
    inbox.shield_weight += shield * aid.shield_seconds;
}
