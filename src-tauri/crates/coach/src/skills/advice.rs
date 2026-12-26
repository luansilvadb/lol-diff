//! The call for one match.

use fighters::Sheets;
use serde::{Deserialize, Serialize};

use super::choose::{choose, letters};
use super::orders::Course;
use super::rules::Rules;
use crate::advise::field;
use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::problem::Problem;
use crate::signals::situation;
use crate::typical::Typical;

/// The keys to put the points still to come in, as the letters Q, W, E and R.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillAdvice {
    /// One letter a point, those that can be spent already first.
    pub order: String,
    /// How many can be spent already.
    pub now: usize,
    /// The keys that are a matter of choice, by which gets its last rank first: the basic
    /// abilities, and the ultimate of whoever ranks it up like any other.
    pub first: String,
    /// Seconds a minute it brings over the worst order that takes one key after the other: how
    /// much there is to win or lose here.
    pub gain: f64,
    /// The best order that finishes another key first, and how many seconds a minute it is behind.
    pub second: Option<(String, f64)>,
    /// Questions asked to the judge.
    pub calls: usize,
}

/// Which ability to rank up at each level from here on, whatever was ranked up so far. `None` when
/// no sheet describes my champion.
pub fn advise_skills(sheets: &Sheets, typical: &Typical, known: &Match) -> Option<SkillAdvice> {
    advise_skills_with(sheets, typical, known, &Effort::default())
}

/// `advise_skills` with a say in how much work it may take.
pub fn advise_skills_with(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<SkillAdvice> {
    try_advise_skills(sheets, typical, known, effort).ok()
}

/// `advise_skills_with`, telling why when there is no answer.
pub fn try_advise_skills(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Result<SkillAdvice, Problem> {
    let advice = advice(sheets, typical, known, effort).ok_or(Problem::NoSheet)?;
    effort.stop.unless(advice)
}

fn advice(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<SkillAdvice> {
    let book = Book::new(sheets, typical);
    let judge = field(&book, known, effort.how(), effort.lineups)?;
    let minute = judge.me.player.minute;
    let rules = Rules::of(book.champion(&judge.me.champion)?);
    let level = judge.me.level_at(minute);
    let seen = known.me.ranks;
    // Before the first point is spent there is nothing to see; later, not having seen it means it
    // went where it usually does.
    let ranks = match seen {
        Some(ranks) => ranks,
        None if level <= 1 => [0; 4],
        None => book.body(&judge.me, minute, true)?.ranks(),
    };
    let course = Course::new(rules, ranks, level);
    let situation = situation(&judge, known, minute);
    let found = choose(&judge, &course, &situation, (true, effort.planner.threads));
    let best = &found.best;
    Some(SkillAdvice {
        order: letters(&best.keys),
        now: course.levels.iter().filter(|&&at| at == level).count(),
        first: letters(&course.filled(&best.keys)),
        gain: best.value - found.worst,
        second: found
            .other
            .map(|other| (letters(&other.keys), best.value - other.value)),
        calls: found.calls,
    })
}
