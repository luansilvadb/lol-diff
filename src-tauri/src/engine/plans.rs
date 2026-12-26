//! Recommendations already worked out, by what was asked, and the matches being followed.

use ::engine::plan::{ItemQuestion, MatchMemory, Plan, Why};
use ::engine::screens::{MatchRequest, WhyRequest};

const PLANS: usize = 64;
// The running match, the simulated one and the sample of the settings.
const MATCHES: usize = 3;

#[derive(Default)]
pub struct Plans {
    // The newest last.
    kept: Vec<Plan>,
    matches: Vec<MatchMemory>,
}

impl Plans {
    pub fn of(&self, question: &ItemQuestion) -> Option<&Plan> {
        self.kept.iter().rev().find(|plan| plan.question == *question)
    }

    /// The newest that worked out what this champion brings to this lane, whoever else is there.
    pub fn near(&self, question: &ItemQuestion) -> Option<&Plan> {
        let seat = |of: &ItemQuestion| (of.me.champion.clone(), of.me.role.clone());
        self.kept.iter().rev().find(|plan| plan.equipped && !plan.failed && seat(&plan.question) == seat(question))
    }

    pub fn keep(&mut self, plan: Plan) {
        self.kept.retain(|kept| kept.question != plan.question);
        self.kept.push(plan);
        if self.kept.len() > PLANS {
            self.kept.remove(0);
        }
    }

    /// What was already found out of the items a "?" card asks about.
    pub fn told(&self, request: &WhyRequest) -> Vec<Why> {
        let playing = self.matches.iter().filter_map(MatchMemory::last);
        let mut all = self.kept.iter().chain(playing).filter(|plan| plan.reasoned);
        all.find(|plan| plan.asked() == request.question).map(|plan| plan.why.numbers(&request.order)).unwrap_or_default()
    }

    /// What is remembered of the match of `request`: nothing yet of a new one.
    pub fn memory(&mut self, request: &MatchRequest) -> &mut MatchMemory {
        let known = self.matches.iter().position(|memory| memory.is_of(request));
        let memory = known.map(|at| self.matches.remove(at)).unwrap_or_default();
        if self.matches.len() >= MATCHES {
            self.matches.remove(0);
        }
        self.matches.push(memory);
        let last = self.matches.len() - 1;
        &mut self.matches[last]
    }
}
