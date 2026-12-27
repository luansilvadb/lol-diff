//! Which ability to rank up at each level: what the champion usually does, at once, or what the
//! fights of this very match say.

use advisor::needed;
use coach::{skills_behind, try_advise_skills, Effort};

use super::book::Book;
use super::question::ItemQuestion;
use super::steps::found;
use crate::SkillOrder;

const KEYS: [char; 4] = ['Q', 'W', 'E', 'R'];
/// Two orders this close are as good as each other: the share the table of usual builds goes by.
const TIE: f64 = 0.04;
/// Ranks of an ultimate like most. Whoever ranks it up further ranks it up like any other.
const ULTIMATE: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skills {
    /// A letter a level, Q W E R; empty for a champion the table does not know.
    pub order: String,
    /// Worked out, and not only the usual ones.
    pub weighed: bool,
}

pub(super) fn usual_skills(book: &Book, question: &ItemQuestion) -> Skills {
    let me = &question.me;
    // A question asked again says which one was chosen for it.
    if let Some(order) = &me.skills {
        return Skills { order: order.clone(), weighed: true };
    }
    let build = me.champion.as_deref().and_then(|id| book.usual(id, me.role.as_deref()));
    Skills { order: build.map(|build| build.skills.clone()).unwrap_or_default(), weighed: false }
}

fn count(order: &str, key: char) -> usize {
    order.chars().filter(|&letter| letter == key).count()
}

/// The keys that are a matter of choice, by which has its last rank first.
fn first(order: &str) -> Vec<char> {
    let chosen = |key: &char| *key != 'R' || count(order, *key) > ULTIMATE;
    let mut keys: Vec<char> = KEYS.into_iter().filter(|key| order.contains(*key) && chosen(key)).collect();
    // One that never gets all of its ranks is the last, however early it is left.
    let last = |key: &char| order.rfind(*key);
    keys.sort_by_key(|key| (std::cmp::Reverse(count(order, *key)), last(key)));
    keys
}

impl Skills {
    /// Whether these ranks are how far somebody following the order would be by now.
    fn followed(&self, ranks: [u8; 4]) -> bool {
        let spent = ranks.iter().map(|&rank| usize::from(rank)).sum();
        let so_far: String = self.order.chars().take(spent).collect();
        KEYS.iter().zip(ranks).all(|(&key, rank)| count(&so_far, key) == usize::from(rank))
    }

    // The points already spent, as the order would have them where it can, for a list of every level.
    fn spent(&self, ranks: [u8; 4]) -> String {
        let mut left = ranks;
        let mut out = String::new();
        for key in self.order.chars().chain(KEYS.into_iter().flat_map(|key| std::iter::repeat_n(key, 6))) {
            let rank = KEYS.iter().position(|&other| other == key).map(|at| &mut left[at]);
            if let Some(rank) = rank.filter(|rank| **rank > 0) {
                *rank -= 1;
                out.push(key);
            }
        }
        out
    }

    // Whether this order, of an earlier moment of the draft, is still about as good as `best`.
    fn stands(&self, book: &Book, question: &ItemQuestion, effort: &Effort, (best, gain): (&str, f64)) -> bool {
        let known = question.known(book);
        let behind = || skills_behind(&book.sheets, &book.typical, &known, effort, [&self.order, best]);
        self.weighed && question.me.ranks.is_none() && behind().is_some_and(|behind| behind <= needed(gain))
    }

    /// What this match asks for. An order stands for as long as the player follows it: one about as
    /// good, seen a level later, is no reason to change one's mind. None when it was called off.
    pub(super) fn chosen(&self, book: &Book, question: &ItemQuestion, effort: &Effort) -> Option<Skills> {
        let ranks = question.me.ranks.unwrap_or_default();
        if self.weighed && question.me.ranks.is_some() && self.followed(ranks) {
            return Some(self.clone());
        }
        let advice = found(try_advise_skills(&book.sheets, &book.typical, &question.known(book), effort))?;
        let Some(advice) = advice else { return Some(self.clone()) };
        if self.stands(book, question, effort, (&advice.order, advice.gain)) {
            return Some(self.clone());
        }
        let spent = self.spent(ranks);
        let whole = |order: &str| format!("{spent}{order}");
        let chosen = whole(&advice.order);
        let tied = advice.second.filter(|(_, behind)| *behind <= TIE * advice.gain);
        let tied = tied.is_some_and(|(order, _)| first(&whole(&order)) == first(&self.order));
        let followed = question.me.ranks.is_some() && self.followed(ranks);
        let kept = tied && followed && first(&chosen) != first(&self.order);
        Some(Skills { order: if kept { self.order.clone() } else { chosen }, weighed: true })
    }

    /// The question with this order gone by, for what is bought to go with it.
    pub(super) fn on(&self, mut question: ItemQuestion) -> ItemQuestion {
        question.me.skills = Some(self.order.clone()).filter(|order| !order.is_empty());
        question
    }

    pub(super) fn shown(&self) -> SkillOrder {
        let levels: Vec<String> = self.order.chars().map(String::from).collect();
        SkillOrder { max: first(&self.order).into_iter().map(String::from).collect(), levels: Some(levels).filter(|all| !all.is_empty()) }
    }
}
