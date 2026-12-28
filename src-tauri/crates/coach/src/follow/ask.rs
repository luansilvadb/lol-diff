//! Asks the engine about many decisions, on several threads.

use fighters::Sheets;

use super::record::Decision;
use super::situation::situation;
use super::weigh::{weigh, Weighed};
use crate::advise::try_advise;
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::Duels;
use crate::parallel;
use crate::typical::Typical;

/// What the short account says of each decision, `others` being items to be valued as well once the
/// engine has chosen. None where a champion has no sheet.
pub fn ask(
    (sheets, typical): (&Sheets, &Typical),
    asked: &[(&Decision, Vec<u32>)],
    duels: &Duels,
    threads: usize,
) -> Vec<Option<Weighed>> {
    let book = Book::new(sheets, typical);
    parallel::map(threads, asked, |(one, others)| {
        weigh(&book, &situation(one), others, duels)
    })
}

/// The first finished item of what the app would answer, with nothing cut short.
pub fn answered(
    (sheets, typical): (&Sheets, &Typical),
    asked: &[&Decision],
    threads: usize,
) -> Vec<Option<u32>> {
    let catalog = advisor::Catalog::new(&sheets.items().cloned().collect::<Vec<_>>());
    let finished = |id: &u32| {
        let kind = catalog.get(*id).map(|item| item.kind);
        kind == Some(advisor::Kind::Finished)
    };
    let mut effort = Effort::default();
    effort.planner.threads = 1;
    parallel::map(threads, asked, |one| {
        let answer = try_advise(sheets, typical, &situation(one), &effort).ok()?;
        answer.order.into_iter().find(finished)
    })
}
