//! What items give, with none of the reasons.

use advisor::{paired, Held, Judge, Scene};
use fighters::Sheets;

use super::look::{looked, Look};
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::counted;
use crate::known::Match;
use crate::parallel;
use crate::problem::Problem;
use crate::typical::Typical;

/// An item as `Why` tells it, without what makes it up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gain {
    pub item: u32,
    pub gain: f64,
    pub scenes: [f64; 3],
}

/// The gains of `why_all`, in a small part of its time: enough to see what a change of the match
/// does to them.
pub fn gains(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    order: &[u32],
    items: &[u32],
    effort: &Effort,
) -> Result<Vec<Gain>, Problem> {
    let book = Book::new(sheets, typical);
    let (asked, looks, _) = looked(&book, known, &[(order, items)], effort)?;
    let bouts: Vec<(&Look, &Held, Scene)> = looks
        .iter()
        .flat_map(|look| [(look, &look.held), (look, &look.without)])
        .flat_map(|(look, held)| Scene::ALL.map(|scene| (look, held, scene)))
        .collect();
    let threads = effort.planner.threads;
    let worth = parallel::map(threads, &bouts, |&(look, held, scene)| {
        let counts = *scene.of(&counted(look.weights));
        let margin = counts.then(|| asked.judge.margin(held, scene, look.minute));
        margin.unwrap_or(0.0) * scene.of(&look.weights)
    });
    let mut left = worth.into_iter();
    let mut next = || Scene::ALL.map(|_| left.next().unwrap_or(0.0));
    let each = looks.iter().map(|look| {
        let (with, without) = (next(), next());
        let scenes = paired(with, without, |with, without| with - without);
        Gain {
            item: look.item,
            gain: scenes.iter().sum::<f64>() + look.walking,
            scenes,
        }
    });
    let all = each.collect();
    effort.stop.unless(all)
}
