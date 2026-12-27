//! Where recommendations are worked out: one at a time, the newest question first. Whoever
//! passes over ten champions waits for the last one only, and what was answered is kept.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use ::engine::plan::{card, match_question, usual, ItemQuestion, Plan, Stop};
use ::engine::screens::{Asker, MatchRequest, Progress, WhyCard, WhyRequest};

use super::failures::{caught, Failures, Situation};
use super::plans::Plans;
use super::work::{further, whole, Over};
use crate::error::{Error, Result};

// Whoever has the turn: a screen with its question, or nobody who could change their mind.
#[derive(Default)]
struct Working {
    of: Option<(Asker, ItemQuestion)>,
    stop: Stop,
}

#[derive(Default)]
struct State {
    // The base the plans are of.
    base: (u32, u32),
    plans: Plans,
    busy: Option<Working>,
    // The latest ticket given to each screen.
    newest: [u64; Asker::COUNT],
}

type Told<T> = std::result::Result<T, String>;
// None when it was called off.
type Solve = Box<dyn Fn(&Over, Plan, &Stop) -> Option<Plan> + Send + Sync>;

pub struct Desk {
    state: Mutex<State>,
    turn: Condvar,
    // Apart only for the tests, which cannot wait for real fights.
    solve: Solve,
    pub failures: Failures,
}

impl Default for Desk {
    fn default() -> Self {
        Desk::new(Failures::default())
    }
}

// Whose turn it is. Given up however the work ends, or nobody would get another.
struct Turn<'a>(&'a Desk);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner).busy = None;
        self.0.turn.notify_all();
    }
}

fn enough(plan: &Plan, wanted: Progress) -> bool {
    Progress::of(Some(plan)) >= wanted
}

impl Desk {
    pub fn new(failures: Failures) -> Self {
        Desk { state: Mutex::default(), turn: Condvar::new(), solve: Box::new(further), failures }
    }

    fn state(&self, over: &Over) -> MutexGuard<'_, State> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        // Another base has other items: nothing of the one before holds.
        if state.base != over.id {
            (state.base, state.plans) = (over.id, Plans::default());
        }
        state
    }

    fn wait<'a>(&self, state: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.turn.wait(state).unwrap_or_else(PoisonError::into_inner)
    }

    // Runs `work` with the turn taken. A failure of the engine is told by what it said. The turn is
    // to be held until what came out is kept: whoever got it before would work that out again.
    fn take<'a, T>(&'a self, mut state: MutexGuard<'_, State>, working: Working, work: impl FnOnce(&Stop) -> T) -> (Told<T>, Turn<'a>) {
        let stop = working.stop.clone();
        state.busy = Some(working);
        drop(state);
        let turn = Turn(self);
        (caught(|| work(&stop)), turn)
    }

    // Works out the next step of `plan`; `keep` stores what came out of it. When a step fails the
    // recommendation stays as it was before it, for everyone who waits: only a new question tries again.
    fn work(&self, state: MutexGuard<'_, State>, over: &Over, by: Option<Asker>, plan: Plan, keep: impl FnOnce(&mut Plans, Plan)) {
        let working = Working { of: by.map(|by| (by, plan.question.clone())), stop: Stop::default() };
        let before = plan.clone();
        let (done, _turn) = self.take(state, working, |stop| (self.solve)(over, plan, stop));
        let done = done.unwrap_or_else(|error| {
            let question = Some(&before.question);
            self.failures.keep(over.id, &error, Situation { question, ..Situation::default() });
            Some(before.failed())
        });
        if let Some(plan) = done {
            keep(&mut self.state(over).plans, plan);
        }
    }

    /// What to bring and buy as asked by a screen before a match. A newer question of the same
    /// screen ends the wait of the one before.
    pub fn before(&self, over: &Over, by: Asker, question: &ItemQuestion, wanted: Progress) -> Result<Plan> {
        let question = &question.clone().ordered();
        let mut state = self.state(over);
        state.plans.retry(question);
        let begun = |plans: &Plans| {
            let known = plans.begun(by, question);
            known.unwrap_or_else(|| usual(over.db, over.book, question).after(plans.brought(by, question)))
        };
        if wanted == Progress::Quick {
            return Ok(begun(&state.plans));
        }
        // Nobody waits for the one before any more.
        let passed = |(of, asked): &(Asker, ItemQuestion)| *of == by && !asked.is_about(question);
        let passed = state.busy.as_ref().filter(|now| now.of.as_ref().is_some_and(passed));
        if let Some(working) = passed {
            working.stop.pull();
        }
        state.newest[by as usize] += 1;
        let ticket = state.newest[by as usize];
        self.turn.notify_all();
        loop {
            let known = begun(&state.plans);
            if enough(&known, wanted) {
                state.plans.keep(by, known.clone());
                return Ok(known);
            }
            if state.newest[by as usize] != ticket {
                return Err(Error::Superseded);
            }
            if state.busy.is_some() {
                state = self.wait(state);
                continue;
            }
            self.work(state, over, Some(by), known, |plans, plan| plans.keep(by, plan));
            state = self.state(over);
        }
    }

    /// What to buy in a running match. Whoever gets the turn answers the latest question of the
    /// match, and that serves everyone waiting. The runes to compare with are those recommended
    /// before it, if any: it is too late to choose others.
    pub fn playing(&self, over: &Over, request: &MatchRequest, wanted: Progress) -> Plan {
        let mut state = self.state(over);
        state.plans.follow(over, request);
        loop {
            let memory = state.plans.memory(request);
            if let Some(failed) = memory.failure() {
                return failed.clone();
            }
            let latest = memory.latest().unwrap_or(request);
            let question = match_question(over.db, latest, memory);
            let known = memory.last().filter(|plan| plan.answers(&question)).cloned();
            if let Some(plan) = known.as_ref().filter(|plan| enough(plan, wanted)) {
                return plan.clone();
            }
            let last = memory.last().cloned();
            let brought = last.clone().or_else(|| state.plans.near(&question).cloned());
            let begun = Plan { equipped: true, ..usual(over.db, over.book, &question).after(brought.as_ref()) };
            if wanted == Progress::Quick {
                return known.or(last.map(|plan| plan.carried(over.db, &question))).unwrap_or(begun);
            }
            if state.busy.is_some() {
                state = self.wait(state);
                continue;
            }
            self.work(state, over, None, known.unwrap_or(begun), |plans, plan| plans.memory(request).remember(over.db, plan));
            state = self.state(over);
        }
    }

    /// What weighed in a recommendation on screen: what is known of it already, or all of it.
    pub fn why(&self, over: &Over, request: &WhyRequest, all: bool) -> Result<WhyCard> {
        let mut state = self.state(over);
        if !all {
            return Ok(card(over.db, over.book, request, &state.plans.told(request)));
        }
        while state.busy.is_some() {
            state = self.wait(state);
        }
        let (card, _turn) = self.take(state, Working::default(), |stop| whole(over, request, stop));
        let card = card.map_err(|error| {
            self.failures.keep(over.id, &error, Situation { request: Some(request), ..Situation::default() });
            Error::NoAnswer(error)
        })?;
        card.ok_or(Error::Superseded)
    }
}

#[cfg(test)]
#[path = "tests/desk.rs"]
mod tests;
