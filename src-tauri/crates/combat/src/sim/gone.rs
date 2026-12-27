//! What becomes of all that was meant for someone who leaves part of the way through a step.

use super::aims::{others, without};
use super::ledger::Ledger;
use super::spill::Aimed;
use super::step::Step;
use crate::model::cast::Waits;

/// What those hitting `j` would add to the damage the others take in a whole step without it.
pub(crate) fn turned<L: Ledger>(step: &Step<L>, j: usize, aimed: &Aimed) -> f64 {
    let (roster, place) = (step.roster, step.roster.local(j));
    let there = others(roster, step.view, j);
    let more = roster.foes(j).enumerate().map(|(a, i)| {
        let aim = &step.aim[i];
        let range = roster.units[i].stats.attack_range + step.view[i].range;
        let mut now = aim.spread(range);
        now[place] = 0.0;
        let now: f64 = now.iter().sum();
        if aim.share[place] <= 0.0 || now <= 0.0 {
            return 0.0;
        }
        let then: f64 = without(aim, place, there).spread(range).iter().sum();
        let team = roster.team(roster.side(j)).filter(|&k| k != j);
        let sent: f64 = team
            .map(|k| step.inbox[k].damage[a] * aimed.loose[k] / aimed.soft[k])
            .sum();
        sent * (then / now - 1.0).max(0.0)
    });
    more.sum()
}

/// Those who had nobody but `j` to use a key on still have the ones that came out in the part of the
/// step for which it was gone. Seldom, and kept out of the way of what every step does.
#[cold]
pub(crate) fn hold_back<L: Ledger>(step: &mut Step<L>, j: usize, gone: f64) {
    let (roster, place) = (step.roster, step.roster.local(j));
    let there = others(roster, step.view, j);
    for i in roster.foes(j).filter(|&i| roster.units[i].keyed > 0) {
        let (unit, aim) = (&roster.units[i], &step.aim[i]);
        if aim.share[place] <= 0.0 {
            continue;
        }
        let mut left = None;
        let memories = &mut step.board.memory[i].casts;
        for (cast, memory) in unit.casts.iter().zip(memories).take(unit.keyed) {
            if memory.used <= 0.0 || !matches!(cast.waits, Waits::Foe) {
                continue;
            }
            let range = cast.range + step.view[i].range;
            // Whoever has all of them in reach has the others too.
            let still = if range >= aim.farthest {
                there
            } else {
                let left = left.get_or_insert_with(|| without(aim, place, there));
                left.open(range)
            };
            let open = aim.open(range);
            if still >= open {
                continue;
            }
            let back = memory.used * gone * (1.0 - still / open);
            memory.used -= back;
            memory.refill.unspend(back);
            if let Some(turn) = &mut memory.turn {
                turn.unspend(back);
            }
            step.board.state[i].mana += back * cast.worth * cast.mana_cost;
            step.keys[i] -= back * cast.worth * cast.casts;
        }
    }
}
