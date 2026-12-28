//! Every answer of the judge, kept, and new questions asked on several threads at once.
//!
//! Questions are collected first and asked in one batch, so which ones are asked, and how many,
//! does not depend on the number of threads.

use std::collections::HashMap;

use super::clock::ANCHORS;
use crate::judge::{Held, Judge, Scene};
use crate::parallel;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Key {
    pub held: u32,
    pub scene: Scene,
    pub anchor: usize,
}

pub(crate) struct Evaluator<'j> {
    judge: &'j dyn Judge,
    threads: usize,
    anchors: [f64; ANCHORS],
    ids: HashMap<Vec<(u32, u64)>, u32>,
    helds: Vec<Held>,
    memo: HashMap<Key, f64>,
    /// Questions asked by others on behalf of this one.
    others: usize,
}

impl<'j> Evaluator<'j> {
    pub fn new(judge: &'j dyn Judge, threads: usize, anchors: [f64; ANCHORS]) -> Self {
        Evaluator {
            judge,
            threads: threads.max(1),
            anchors,
            ids: HashMap::new(),
            helds: Vec::new(),
            memo: HashMap::new(),
            others: 0,
        }
    }

    /// The number standing for this inventory in keys.
    pub fn intern(&mut self, held: Held) -> u32 {
        let content: Vec<(u32, u64)> = held
            .items()
            .iter()
            .map(|item| (item.id, item.units.to_bits()))
            .collect();
        let next = self.helds.len() as u32;
        let id = *self.ids.entry(content).or_insert(next);
        if id == next {
            self.helds.push(held);
        }
        id
    }

    pub fn calls(&self) -> usize {
        self.memo.len() + self.others
    }

    pub fn count(&mut self, calls: usize) {
        self.others += calls;
    }

    /// One that asks about the match as the judge says it might also be.
    pub fn elsewhere(&self) -> Option<Evaluator<'j>> {
        let judge = self.judge.elsewhere()?;
        Some(Evaluator::new(judge, self.threads, self.anchors))
    }

    /// One that asks about the match with me as strong as is usual.
    pub fn usual(&self) -> Option<Evaluator<'j>> {
        let judge = self.judge.usual()?;
        Some(Evaluator::new(judge, self.threads, self.anchors))
    }

    /// Whoever asked has stopped waiting.
    pub fn stopped(&self) -> bool {
        self.judge.stopped()
    }

    pub fn get(&self, key: Key) -> f64 {
        self.memo.get(&key).copied().unwrap_or(0.0)
    }

    fn ask(&self, key: Key) -> f64 {
        let held = self.helds.get(key.held as usize);
        let Some((held, &minute)) = held.zip(self.anchors.get(key.anchor)) else {
            return 0.0;
        };
        let margin = self.judge.margin(held, key.scene, minute);
        // One broken answer must not turn every comparison into nonsense.
        if margin.is_finite() {
            margin
        } else {
            0.0
        }
    }

    /// What each of `asked` brings at a minute that is none of the anchors.
    pub fn margins(&mut self, asked: &[(&Held, Scene)], minute: f64) -> Vec<f64> {
        let judge = self.judge;
        let threads = self.threads.min(asked.len() / 2);
        self.others += asked.len();
        parallel::map(threads, asked, |&(held, scene)| {
            let margin = judge.margin(held, scene, minute);
            if margin.is_finite() {
                margin
            } else {
                0.0
            }
        })
    }

    /// Asks everything in `keys` that has not been asked yet.
    pub fn fill(&mut self, mut keys: Vec<Key>) {
        keys.sort_unstable();
        keys.dedup();
        keys.retain(|key| !self.memo.contains_key(key));
        let this = &*self;
        // A thread is not worth starting for a single question.
        let threads = self.threads.min(keys.len() / 2);
        let answers = parallel::map(threads, &keys, |&key| (key, this.ask(key)));
        self.memo.extend(answers);
    }
}
