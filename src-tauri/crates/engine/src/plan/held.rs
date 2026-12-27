//! A recommendation before a match, held as one in a match is: it is looked for again only when
//! somebody in it is another, and gives way only to one that is clearly better.

use super::answer::Plan;
use super::book::Book;
use super::question::{ItemQuestion, ItemSeat, LastPlan};

const LANES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];
/// Of those known before, how many may be gone for it to be the same draft: one was swapped.
const SWAPPED: usize = 1;

fn place(seat: &ItemSeat) -> usize {
    LANES.iter().position(|&lane| seat.role.as_deref() == Some(lane)).unwrap_or(LANES.len())
}

/// The champions of one side that are not there any more.
fn gone(before: &[ItemSeat], now: &[ItemSeat]) -> usize {
    before.iter().filter(|seat| !now.iter().any(|other| other.champion == seat.champion)).count()
}

impl ItemQuestion {
    /// The same question however the others are listed: the client may tell them in another order.
    pub fn ordered(mut self) -> ItemQuestion {
        for seats in [&mut self.allies, &mut self.enemies] {
            seats.sort_by(|one, other| place(one).cmp(&place(other)).then_with(|| one.champion.cmp(&other.champion)));
        }
        self
    }

    /// Whether both ask the same, whatever was recommended before.
    pub fn is_about(&self, other: &ItemQuestion) -> bool {
        let bare = |of: &ItemQuestion| ItemQuestion { previous: None, ..of.clone() };
        bare(self) == bare(other)
    }

    /// Whether both are about the same champion in the same lane.
    pub fn is_mine(&self, other: &ItemQuestion) -> bool {
        (&self.me.champion, &self.me.role) == (&other.me.champion, &other.me.role)
    }

    /// Whether this is a later moment of the draft of `earlier`: more were picked, or one was swapped.
    pub fn goes_on_from(&self, earlier: &ItemQuestion) -> bool {
        let gone = gone(&earlier.allies, &self.allies) + gone(&earlier.enemies, &self.enemies);
        self.is_mine(earlier) && gone <= SWAPPED
    }

    /// Whether this is the match the draft of `earlier` was for.
    pub fn is_match_of(&self, earlier: &ItemQuestion) -> bool {
        let known = earlier.allies.len() + earlier.enemies.len();
        self.goes_on_from(earlier) && known > 0 && gone(&earlier.allies, &self.allies) + gone(&earlier.enemies, &self.enemies) == 0
    }
}

impl Plan {
    /// Whether an answer to another question is held on to until this one is worked out.
    pub(super) fn is_reopened(&self) -> bool {
        self.question.previous.as_ref().is_some_and(|last| last.reopened)
    }

    /// This recommendation, whole, for a question about other people: to be weighed again.
    pub fn reopened(&self, question: &ItemQuestion) -> Plan {
        let previous = self.previous.clone().map(|last| LastPlan { reopened: true, ..last });
        let question = ItemQuestion { previous: previous.clone(), ..question.clone() };
        Plan { question, previous, equipped: false, settled: false, reasoned: false, failed: false, ..self.clone() }
    }

    /// Whether the items go with the keystone that was brought to the match of `question`: whoever
    /// brought another than the one recommended may be playing another way.
    pub fn suits(&self, book: &Book, question: &ItemQuestion) -> bool {
        book.suits(&question.me, &self.order)
    }

    /// What a match goes on from, this being the recommendation of its draft.
    pub fn taken_into(&self, question: &ItemQuestion) -> Plan {
        let seats = |of: &ItemQuestion| -> Vec<(Option<String>, Option<String>)> {
            of.allies.iter().chain(&of.enemies).map(|seat| (seat.champion.clone(), seat.role.clone())).collect()
        };
        if seats(&self.question) == seats(question) {
            return self.clone();
        }
        let previous = self.previous.clone().map(|last| LastPlan { reopened: true, ..last });
        Plan { previous, ..self.clone() }
    }
}
