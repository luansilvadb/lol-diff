//! A cooldown each enemy keeps of its own: a use goes out on every one of them that has its own at
//! hand, instead of one on all of them together. How much of one that is for each: `per_target`.

use super::at_line;
use super::constants::{MAX_CASTS, MAX_SIDE, MAX_TRIGGERED};
use super::events::Events;
use super::ledger::Ledger;
use super::seek;
use super::step::Step;
use super::trigger_events::{happened, on_target};
use super::triggers::{aimed, fire, let_through};
use crate::input::Event;
use crate::model::cast::{Cast, Trigger};

/// What one slot would do on each enemy, how much of that it would pay for, and how surely one
/// use of what set it off got to each.
#[derive(Clone, Copy, Default)]
struct Wants {
    slot: usize,
    uses: [f64; MAX_SIDE],
    paid: [f64; MAX_SIDE],
    cover: [f64; MAX_SIDE],
}

/// `recharge::share` for the cooldowns of slot `clock`.
pub(crate) fn share<L: Ledger>(step: &mut Step<L>, i: usize, clock: usize, events: &Events) {
    let roster = step.roster;
    let casts = &roster.units[i].casts;
    let regained = roster.regained(casts[clock].recharge, casts[clock].stored) * step.dt;
    let first = step.heading.is_none();
    if let Some(each) = step.board.memory[i].casts[clock].each.as_mut().filter(|_| first) {
        each.pass(regained);
    }
    let mut waiting = [Wants::default(); MAX_CASTS + MAX_TRIGGERED];
    let (mut count, mut wanted, mut mana) = (0, [0.0; MAX_SIDE], 0.0);
    let mut cover = [0.0_f64; MAX_SIDE];
    for (c, cast) in casts.iter().enumerate() {
        let Some(trigger) = cast
            .trigger
            .as_ref()
            .filter(|t| !t.uncapped && t.clock == clock && at_line::turn(step, t))
        else {
            continue;
        };
        let wants = of(step, i, c, (cast, trigger), events);
        wanted.iter_mut().zip(wants.paid).for_each(|(all, own)| *all += own);
        cover.iter_mut().zip(wants.cover).for_each(|(most, own)| *most = most.max(own));
        mana += wants.paid.iter().sum::<f64>() * cast.mana_cost;
        waiting[count] = wants;
        count += 1;
    }
    let paid_for = if mana > 0.0 {
        (step.board.state[i].mana / mana).min(1.0)
    } else {
        1.0
    };
    let Some(each) = step.board.memory[i].casts[clock].each.as_mut() else {
        return;
    };
    let share = each.take(&wanted, &cover, paid_for);
    for wants in waiting.iter().take(count) {
        let Some(trigger) = casts[wants.slot].trigger.as_ref() else {
            continue;
        };
        let uses: [f64; MAX_SIDE] = std::array::from_fn(|k| wants.uses[k] * share[k]);
        let paid: f64 = wants.paid.iter().zip(share).map(|(paid, share)| paid * share).sum();
        let went = (uses.iter().sum(), paid);
        fire(step, i, wants.slot, trigger, Some(uses), went, events);
    }
}

fn of<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    (cast, trigger): (&Cast, &Trigger),
    events: &Events,
) -> Wants {
    let (times, landed) = happened(step, i, c, (cast, trigger), events);
    let allowed = let_through(step, i, (cast, trigger), times, landed.is_some());
    if allowed <= 0.0 {
        return Wants::default();
    }
    // What the holder's own conditions and reach leave of each.
    let left = allowed / times;
    let (hits, cover) = match landed {
        Some(landed) => {
            let casts = &step.roster.units[i].casts;
            (landed, reached(trigger.event, (events, casts), &landed))
        }
        None => {
            let one = aimed(step, i, c, None);
            (one.map(|share| share * times), one)
        }
    };
    let uses = hits.map(|hits| hits.min(1.0) * left);
    // Nobody's cooldown is spent on whom its conditions leave out.
    let mut paid = uses;
    if !matches!(trigger.event, Event::Nth { .. }) {
        let bearing = seek::found(trigger, events);
        on_target(step, i, (trigger, bearing), &mut paid);
    }
    Wants { slot: c, uses, paid, cover }
}

/// How surely one use of what `landed` got to each enemy. Where the event counts no uses, it is one
/// split among whom it landed on.
fn reached(
    event: Event,
    (events, casts): (&Events, &[Cast]),
    landed: &[f64; MAX_SIDE],
) -> [f64; MAX_SIDE] {
    match event {
        Event::Counted(counted) => events.reached(counted, &events.again, casts),
        // What lands once leaves those applied once more out, as `landed_once` does.
        Event::Landed(counted) => events.reached(counted, &[0.0; MAX_SIDE], casts),
        _ => {
            let total: f64 = landed.iter().sum();
            landed.map(|hit| if total > 0.0 { hit / total } else { 0.0 })
        }
    }
}
