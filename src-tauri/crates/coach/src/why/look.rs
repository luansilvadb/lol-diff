//! The moment each item is looked at: a little after it is ready, with what I hold then.

use std::sync::Arc;

use advisor::{follow, scene_weights, Held, Scene, Timeline, SECONDS_PER_SPEED};

use crate::advise::{opening, Question};
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::{counted, Fight, MatchJudge, Stage};
use crate::known::Match;
use crate::parallel;
use crate::problem::Problem;

/// Minutes after it is ready at which an item is looked at: about halfway to the next one.
const SETTLED: f64 = 5.0;

pub(super) struct Look<'b> {
    pub item: u32,
    /// The item as it is by then.
    pub id: u32,
    pub minute: f64,
    pub held: Held,
    /// What I hold when the item is not there.
    pub without: Held,
    /// How often each scene comes up.
    pub weights: [f64; 3],
    /// What it brings by getting me around faster.
    pub walking: f64,
    pub stage: Arc<Stage<'b>>,
}

/// `id`, or what it has turned into by then.
fn grown(book: &Book, held: &Held, id: u32) -> Option<u32> {
    if held.has(id) {
        return Some(id);
    }
    let sheet = book.items.iter().find(|sheet| sheet.id == id)?;
    let next = sheet.growth.iter().find_map(|growth| growth.becomes)?;
    held.has(next).then_some(next)
}

/// The match, and those of `items` it gets to when I buy in this `order`.
pub(super) fn looked<'b>(
    book: &'b Book<'b>,
    known: &Match,
    order: &[u32],
    items: &[u32],
    effort: &Effort,
) -> Result<(Question<'b>, Vec<Look<'b>>), Problem> {
    let asked = opening(book, known, effort.how(), effort.lineups).ok_or(Problem::NoSheet)?;
    let path = follow(&book.catalog, &asked.request, &effort.planner, order);
    let looks = looks(&asked, &path, items, effort.planner.threads);
    Ok((asked, looks))
}

fn looks<'b>(
    asked: &Question<'b>,
    path: &Timeline,
    items: &[u32],
    threads: usize,
) -> Vec<Look<'b>> {
    let judge: &MatchJudge<'b> = &asked.judge;
    let (book, request) = (judge.book, &asked.request);
    let look = |&item: &u32| {
        let ready = path.completions().iter().find(|(done, _)| *done == item);
        let minute = ready?.1 + SETTLED;
        let held = path.held_at(&book.catalog, minute);
        let id = grown(book, &held, item)?;
        let others = held.items().iter().copied().filter(|other| other.id != id);
        let speed = book.catalog.get(id).map_or(0.0, |item| item.speed);
        let now = request.player.minute;
        Some(Look {
            item,
            id,
            minute,
            without: Held::new(others.collect()),
            held,
            weights: scene_weights(judge.me.lane, now, &request.situation, minute),
            walking: speed * SECONDS_PER_SPEED,
            stage: judge.stage(minute),
        })
    };
    parallel::map(threads, items, look)
        .into_iter()
        .flatten()
        .collect()
}

impl Look<'_> {
    /// Every fight that comes up often enough to count.
    pub fn fights(&self) -> Vec<(Scene, &Fight)> {
        let scenes = Scene::ALL.into_iter().zip(counted(self.weights));
        let scenes = scenes.filter(|(_, counted)| *counted);
        let fights = scenes.flat_map(|(scene, _)| {
            let all = scene.of(&self.stage.fights).iter();
            all.map(move |fight| (scene, fight))
        });
        fights.collect()
    }
}
