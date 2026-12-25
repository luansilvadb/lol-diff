//! Where recommendations of items are worked out: one at a time, the newest question first. Whoever
//! passes over ten champions waits for the last one only, and what was answered is kept.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use ::engine::plan::{effort, match_question, usual, Book, ItemQuestion, Plan};
use ::engine::screens::{Asker, MatchRequest, Progress};
use ::engine::Db;

use super::plans::Plans;
use super::priority::GiveWay;
use crate::error::{Error, Result};

// A recommendation is no faster on more.
const MOST_THREADS: usize = 8;

#[derive(Default)]
struct State {
    // The base the plans are of.
    base: (u32, u32),
    plans: Plans,
    busy: bool,
    // The latest ticket given to each screen.
    newest: [u64; Asker::COUNT],
}

type Solve = Box<dyn Fn(&Over, &ItemQuestion, Option<Plan>) -> Plan + Send + Sync>;

pub struct Desk {
    state: Mutex<State>,
    turn: Condvar,
    // Apart only for the tests, which cannot wait for real fights.
    solve: Solve,
}

impl Default for Desk {
    fn default() -> Self {
        Desk { state: Mutex::default(), turn: Condvar::new(), solve: Box::new(worked_out) }
    }
}

// Whose turn it is. Given up however the work ends, or nobody would get another.
struct Turn<'a>(&'a Desk);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.state.lock().unwrap_or_else(PoisonError::into_inner).busy = false;
        self.0.turn.notify_all();
    }
}

/// The base a question is asked over.
pub struct Over<'a> {
    pub id: (u32, u32),
    pub db: &'a Db,
    pub book: &'a Book,
}

// The game comes first: at most half of the processor.
fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    (cores / 2).clamp(1, MOST_THREADS)
}

fn enough(plan: &Plan, wanted: Progress) -> bool {
    Progress::of(Some(plan)) >= wanted
}

// The next step of a plan: the items, then what each is there for.
fn worked_out(over: &Over, question: &ItemQuestion, known: Option<Plan>) -> Plan {
    let effort = effort(threads());
    let _quiet = GiveWay::now();
    match known {
        Some(plan) if plan.settled => plan.explained(over.db, over.book, &effort),
        _ => Plan::advise(over.db, over.book, question, &effort),
    }
}

impl Desk {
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

    // Takes the turn and works `question` out; `keep` stores what came out of it.
    fn work(
        &self, mut state: MutexGuard<'_, State>, over: &Over, question: &ItemQuestion, known: Option<Plan>,
        keep: impl FnOnce(&mut Plans, Plan),
    ) {
        state.busy = true;
        drop(state);
        let _turn = Turn(self);
        let plan = (self.solve)(over, question, known);
        keep(&mut self.state(over).plans, plan);
    }

    /// What to buy as asked by a screen before a match. A newer question of the same screen ends
    /// the wait of the one before.
    pub fn before(&self, over: &Over, by: Asker, question: &ItemQuestion, wanted: Progress) -> Result<Plan> {
        let mut state = self.state(over);
        if wanted == Progress::Quick {
            return Ok(state.plans.of(question).cloned().unwrap_or_else(|| usual(over.db, over.book, question)));
        }
        state.newest[by as usize] += 1;
        let ticket = state.newest[by as usize];
        self.turn.notify_all();
        loop {
            let known = state.plans.of(question).cloned();
            if let Some(plan) = known.as_ref().filter(|plan| enough(plan, wanted)) {
                return Ok(plan.clone());
            }
            if state.newest[by as usize] != ticket {
                return Err(Error::Superseded);
            }
            if state.busy {
                state = self.wait(state);
                continue;
            }
            self.work(state, over, question, known, Plans::keep);
            state = self.state(over);
        }
    }

    /// What to buy in a running match. Whoever gets the turn answers the latest question of the
    /// match, and that serves everyone waiting.
    pub fn playing(&self, over: &Over, request: &MatchRequest, wanted: Progress) -> Plan {
        let mut state = self.state(over);
        state.plans.memory(request).follow(over.db, over.book, request);
        loop {
            let memory = state.plans.memory(request);
            let latest = memory.latest().unwrap_or(request);
            let question = match_question(over.db, latest, memory);
            let known = memory.last().filter(|plan| plan.answers(&question)).cloned();
            if let Some(plan) = known.as_ref().filter(|plan| enough(plan, wanted)) {
                return plan.clone();
            }
            if wanted == Progress::Quick {
                let last = memory.last().map(|plan| plan.carried(over.db, &question));
                return known.or(last).unwrap_or_else(|| usual(over.db, over.book, &question));
            }
            if state.busy {
                state = self.wait(state);
                continue;
            }
            self.work(state, over, &question, known, |plans, plan| plans.memory(request).remember(over.db, plan));
            state = self.state(over);
        }
    }
}

#[cfg(test)]
#[path = "tests/desk.rs"]
mod tests;
