//! Whether an order of the abilities chosen for another match is still good for this one.

use std::collections::BTreeSet;

use fighters::Sheets;

use super::ask::{levels, walk, Answers};
use super::first::finished_first;
use super::orders::Course;
use super::rules::{Rules, KEYS};
use crate::advise::field;
use crate::book::Book;
use crate::effort::Effort;
use crate::known::Match;
use crate::signals::situation;
use crate::tested::Allowed;
use crate::typical::Typical;

/// How many seconds of fighting a minute one order is behind another in this match, both from the
/// first point on. One that nobody who brings my keystone goes by is behind by as much as there is.
/// `None` when no sheet describes my champion.
pub fn skills_behind(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
    [order, best]: [&str; 2],
) -> Option<f64> {
    let book = Book::new(sheets, typical);
    let judge = field(&book, known, effort.how(), effort.lineups)?;
    let allowed = Allowed::to_me(&judge);
    if finished_first(order).is_some_and(|first| !allowed.finishes(first, &[])) {
        return Some(f64::INFINITY);
    }
    let minute = judge.me.player.minute;
    let rules = Rules::of(book.champion(&judge.me.champion)?);
    let course = Course::new(rules, [0; 4], judge.me.level_at(minute));
    let spans = levels(&judge, &situation(&judge, known, minute));
    let keys = |order: &str| -> Vec<usize> {
        let place = |letter: char| KEYS.iter().position(|&key| key == letter);
        order.chars().filter_map(place).collect()
    };
    let (order, best) = (keys(order), keys(best));
    let lived: BTreeSet<u8> = spans.iter().map(|(level, _)| *level).collect();
    let both = [&order, &best]
        .into_iter()
        .flat_map(|keys| walk(&course, keys));
    let wanted = both.filter(|(level, _)| lived.contains(level)).collect();
    let answers = Answers::ask(&judge, &spans, wanted, effort.planner.threads);
    Some(answers.sum(&course, &best) - answers.sum(&course, &order))
}
