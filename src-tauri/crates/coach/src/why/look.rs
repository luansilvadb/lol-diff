//! The moment each item is looked at: a little after it is ready, with what I hold then.

use std::sync::Arc;

use advisor::{
    follow, follow_far, scene_weights, Held, HeldItem, Scene, Timeline, SECONDS_PER_SPEED,
};
use fighters::Sheets;

use crate::advise::{opening, Question};
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::{counted, Fight, MatchJudge, Stage};
use crate::known::Match;
use crate::parallel;
use crate::problem::Problem;
use crate::typical::Typical;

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
    /// Only a longer match than usual gets to it.
    pub long: bool,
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

/// What I hold with `part` back in the place of what it has been built into.
fn unbuilt(book: &Book, held: &Held, part: u32) -> Option<Held> {
    let uses = |one: &&HeldItem| book.catalog.uses(one.id, part);
    let into = held.items().iter().find(uses)?.id;
    let others = held.items().iter().copied().filter(|one| one.id != into);
    let back = HeldItem {
        id: part,
        units: 0.0,
    };
    Some(Held::new(others.chain([back]).collect()))
}

/// An order I may buy in, and the items of it asked about.
pub type Of<'a> = (&'a [u32], &'a [u32]);

/// The match, and of each of `orders` the items it gets to when I buy that way, those of the first
/// order first and how many they are. Opening the match is slow, so it is opened once for all.
pub(super) fn looked<'b>(
    book: &'b Book<'b>,
    known: &Match,
    orders: &[Of],
    effort: &Effort,
) -> Result<(Question<'b>, Vec<Look<'b>>, usize), Problem> {
    let asked = opening(book, known, effort.how(), effort.lineups).ok_or(Problem::NoSheet)?;
    let (catalog, config) = (&book.catalog, &effort.planner);
    let each = parallel::map(config.threads, orders, |&(order, items)| {
        let near = follow(catalog, &asked.request, config, order);
        let done = |id: &u32| near.completions().iter().any(|(one, _)| one == id);
        let later = !effort.ordinary && !items.iter().all(done);
        let far = later.then(|| follow_far(catalog, &asked.request, config, order));
        looks(&asked, (&near, far.as_ref()), items, effort)
    });
    let first = each.first().map_or(0, Vec::len);
    Ok((asked, each.into_iter().flatten().collect(), first))
}

/// Whether only a match longer than usual gets to `item`: what `Why::long` will say of it, known
/// before any fight is run.
pub fn is_long(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    order: &[u32],
    item: u32,
) -> bool {
    let (book, effort) = (Book::new(sheets, typical), Effort::default());
    let Some(asked) = opening(&book, known, effort.how(), effort.lineups) else {
        return false;
    };
    let (catalog, config) = (&book.catalog, &effort.planner);
    let gets = |path: Timeline| path.completions().iter().any(|&(done, _)| done == item);
    !gets(follow(catalog, &asked.request, config, order))
        && gets(follow_far(catalog, &asked.request, config, order))
}

fn looks<'b>(
    asked: &Question<'b>,
    (near, far): (&Timeline, Option<&Timeline>),
    items: &[u32],
    effort: &Effort,
) -> Vec<Look<'b>> {
    let judge: &MatchJudge<'b> = &asked.judge;
    let (book, request) = (judge.book, &asked.request);
    let look = |&item: &u32| {
        let ready = |path: &Timeline| {
            let done = path.completions().iter().find(|(done, _)| *done == item);
            done.map(|&(_, at)| at)
        };
        // What an ordinary match gets to is told by it alone, whatever a longer one would add.
        let soon = ready(near).map(|at| (near, at));
        let long = soon.is_none();
        let (path, ready) = soon.or_else(|| far.and_then(|far| Some((far, ready(far)?))))?;
        let minute = ready + SETTLED;
        let held = path.held_at(&book.catalog, minute);
        // Asked of by itself, a part already built into something bigger is told as it was held.
        let (id, held) = match grown(book, &held, item) {
            Some(id) => (id, held),
            None if effort.ordinary => return None,
            None => (item, unbuilt(book, &held, item)?),
        };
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
            long,
        })
    };
    parallel::map(effort.planner.threads, items, look)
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
