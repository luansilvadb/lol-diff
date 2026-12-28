//! What was recommended for each bag of a match. Whoever goes back to one, by undoing a purchase or
//! selling what was bought, is told that again, and not what the path became in between.

use super::answer::Plan;
use super::question::ItemQuestion;

/// The last answer for each bag.
#[derive(Default)]
pub(super) struct Bags(Vec<Plan>);

// The same items, however they are listed.
fn bag(question: &ItemQuestion) -> Vec<u32> {
    let mut ids: Vec<u32> = question.held().collect();
    ids.sort_unstable();
    ids
}

impl Bags {
    /// A plan carried into the match, or one that was not worked out, is nothing to go back to.
    pub fn keep(&mut self, plan: &Plan) {
        let weighed = plan.previous.as_ref().is_some_and(|last| !last.reopened);
        if !plan.settled || plan.failed || !weighed {
            return;
        }
        let of = bag(&plan.question);
        self.0.retain(|kept| bag(&kept.question) != of);
        self.0.push(plan.clone());
    }

    pub fn of(&self, question: &ItemQuestion) -> Option<&Plan> {
        let of = bag(question);
        self.0.iter().find(|kept| bag(&kept.question) == of)
    }
}
