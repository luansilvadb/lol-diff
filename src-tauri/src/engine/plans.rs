//! Recommendations already worked out, by what was asked, and the matches being followed.

use ::engine::plan::{match_question, ItemQuestion, MatchMemory, Plan, Why};
use ::engine::screens::{Asker, MatchRequest, WhyRequest};

use super::work::Over;

const PLANS: usize = 64;
// The running match, the simulated one and the sample of the settings.
const MATCHES: usize = 3;

/// Where an answer is on screen. The window about one champion shows the same draft; the page of a
/// champion has nothing to do with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Page,
    Draft,
}

impl From<Asker> for Place {
    fn from(by: Asker) -> Place {
        match by {
            Asker::Page => Place::Page,
            Asker::Draft | Asker::Details => Place::Draft,
        }
    }
}

#[derive(Default)]
pub struct Plans {
    // The newest last.
    kept: Vec<(Place, Plan)>,
    matches: Vec<MatchMemory>,
}

impl Plans {
    fn newest(&self, place: Option<Place>) -> impl Iterator<Item = &Plan> {
        self.kept.iter().rev().filter(move |(at, _)| place.is_none_or(|place| place == *at)).map(|(_, plan)| plan)
    }

    /// What there is for a question at once: its answer or, until there is one, the whole of what the
    /// screen has about the same draft. A screen that has nothing takes the answer of another one.
    pub fn begun(&self, by: Asker, question: &ItemQuestion) -> Option<Plan> {
        let own = || self.newest(Some(by.into()));
        let answers = |plan: &&Plan| plan.question.is_about(question);
        let earlier = |plan: &&Plan| plan.settled && !plan.is_generic() && question.goes_on_from(&plan.question);
        if let Some(plan) = own().find(answers) {
            return Some(plan.clone());
        }
        let held = own().find(earlier).map(|plan| plan.reopened(question));
        held.or_else(|| self.newest(None).find(answers).cloned())
    }

    /// The newest that worked out what the champion brings to this draft, as far as it got.
    pub fn brought(&self, by: Asker, question: &ItemQuestion) -> Option<&Plan> {
        self.newest(Some(by.into())).find(|plan| plan.equipped && !plan.failed && question.goes_on_from(&plan.question))
    }

    /// The newest that worked out what this champion brings to this lane, whoever else is there.
    pub fn near(&self, question: &ItemQuestion) -> Option<&Plan> {
        self.newest(None).find(|plan| plan.equipped && !plan.failed && question.is_mine(&plan.question))
    }

    pub fn keep(&mut self, by: Asker, plan: Plan) {
        let place = by.into();
        self.kept.retain(|(at, kept)| *at != place || !kept.question.is_about(&plan.question));
        self.kept.push((place, plan));
        if self.kept.len() > PLANS {
            self.kept.remove(0);
        }
    }

    /// What failed is tried again.
    pub fn retry(&mut self, question: &ItemQuestion) {
        self.kept.retain(|(_, plan)| !(plan.failed && plan.question.is_about(question)));
    }

    /// What was already found out of the items a "?" card asks about.
    pub fn told(&self, request: &WhyRequest) -> Vec<Why> {
        let playing = self.matches.iter().filter_map(MatchMemory::last);
        let mut all = self.newest(None).chain(playing).filter(|plan| plan.reasoned);
        all.find(|plan| plan.asked() == request.question).map(|plan| plan.why.numbers(&request.order)).unwrap_or_default()
    }

    /// Takes in what the request shows of its match, which goes on from what its draft ended with
    /// where that goes with what was brought.
    pub fn follow(&mut self, over: &Over, request: &MatchRequest) {
        let memory = self.memory(request);
        memory.follow(over.db, over.book, request);
        memory.retry();
        if memory.last().is_some() {
            return;
        }
        let question = match_question(over.db, request, memory);
        let whole = |plan: &Plan| plan.settled && !plan.is_generic();
        let ended = |plan: &&Plan| whole(plan) && question.is_match_of(&plan.question) && plan.suits(over.book, &question);
        let ended = self.newest(Some(Place::Draft)).find(ended).map(|plan| plan.taken_into(&question));
        if let Some(plan) = ended {
            self.memory(request).remember(over.db, plan);
        }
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
