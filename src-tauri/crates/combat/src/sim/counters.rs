//! Effects that count: every n-th event, marks to spend and burns to keep up.

use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::smooth::{completed, covered, refreshed};
use super::status::apply;
use super::step::Step;
use crate::outcome::Source;

pub(crate) fn cycles<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (c, cycle) in roster.units[i].offense.cycles.iter().enumerate() {
        let landed = events.each(cycle.counted);
        let total: f64 = landed.iter().sum();
        if total <= 0.0 {
            continue;
        }
        let counts = &mut step.board.memory[i].cycles[c];
        let mut done = [0.0; MAX_SIDE];
        if cycle.per_target {
            for ((count, done), new) in counts.iter_mut().zip(&mut done).zip(landed) {
                *done = completed(*count + new, cycle.every) - completed(*count, cycle.every);
                *count += new;
            }
        } else {
            let all = completed(counts[0] + total, cycle.every) - completed(counts[0], cycle.every);
            counts[0] += total;
            done = landed.map(|new| all * new / total);
        }
        let by = Source::Effect(usize::from(cycle.source));
        step.volley(i, &cycle.per_stack, &landed, Blow::AIMED, by);
        step.volley(i, &cycle.hits, &done, Blow::AIMED, by);
        apply(
            step,
            i,
            &cycle.crowd.controls,
            &cycle.crowd.slows,
            (&done, f64::INFINITY),
            by,
        );
    }
}

pub(crate) fn marks<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (m, mark) in roster.units[i].offense.marks.iter().enumerate() {
        let applied = events.each(mark.applied);
        let spending = events.each(mark.spent);
        let mut spent = [0.0; MAX_SIDE];
        let marks = &mut step.board.memory[i].marks[m];
        for k in 0..MAX_SIDE {
            let on = (marks[k] + applied[k]).min(1.0);
            spent[k] = on.min(spending[k]);
            marks[k] = (on - spent[k] - step.dt / mark.seconds).max(0.0);
        }
        let by = Source::Effect(usize::from(mark.source));
        step.volley(i, &mark.hits, &spent, Blow::AIMED, by);
        apply(
            step,
            i,
            &mark.crowd.controls,
            &mark.crowd.slows,
            (&spent, f64::INFINITY),
            by,
        );
    }
}

pub(crate) fn burns<L: Ledger>(step: &mut Step<L>, i: usize, events: &Events) {
    let roster = step.roster;
    for (b, burn) in roster.units[i].offense.burns.iter().enumerate() {
        let applied = events.each(burn.applied);
        let mut on = [0.0; MAX_SIDE];
        let lasting = &mut step.board.memory[i].burns[b];
        for ((left, on), hits) in lasting.iter_mut().zip(&mut on).zip(applied) {
            *left = refreshed(*left, burn.seconds, hits);
            *on = covered(*left, step.dt) * step.dt;
            *left = (*left - step.dt).max(0.0);
        }
        step.caught(i, &mut on);
        let by = Source::Effect(usize::from(burn.source));
        step.volley(i, &burn.hits, &on, Blow::STAYS, by);
    }
}
