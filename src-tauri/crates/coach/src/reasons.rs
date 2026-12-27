//! Why an answer came out as it did, and what others would have been worth. For development.

use std::time::Instant;

use advisor::{appraise, explain, paired, scene_weights, Held, HeldItem, Judge, Kind, Scene};
use fighters::Sheets;

use crate::advise::{answer, question, Question, SOON};
use crate::answer::{Answer, Matchup, Reasons};
use crate::book::Book;
use crate::effort::Effort;
use crate::judge::MatchJudge;
use crate::known::Match;
use crate::typical::{holding, Typical};

/// What a question costs, with what I hold now and later.
fn cost(judge: &MatchJudge, minute: f64) -> [f64; 3] {
    const TIMES: usize = 40;
    Scene::ALL.map(|scene| {
        let held = judge.me.held_at(judge.book, minute + 15.0);
        // The first question also puts everyone in place.
        std::hint::black_box(judge.margin(&held, scene, minute));
        let begun = Instant::now();
        for _ in 0..TIMES {
            std::hint::black_box(judge.margin(&held, scene, minute));
        }
        begun.elapsed().as_secs_f64() * 1e6 / TIMES as f64
    })
}

/// What each finished item and pair of boots gives by scene, bought first.
fn first(book: &Book, asked: &Question) -> Vec<(u32, [f64; 3])> {
    const AHEAD: f64 = 10.0;
    let (judge, now) = (&asked.judge, asked.request.player.minute);
    let allowed = asked.request.candidates.as_deref().unwrap_or_default();
    let minute = now + AHEAD;
    let weights = scene_weights(judge.me.lane, now, &asked.request.situation, minute);
    let owned = judge.me.held_at(book, now).items().to_vec();
    let margins = |held: Vec<HeldItem>| {
        let held = Held::new(held);
        Scene::ALL.map(|scene| judge.margin(&held, scene, minute))
    };
    let base = margins(owned.clone());
    let whole = |kind| matches!(kind, Kind::Finished | Kind::Boots);
    let finished = book.catalog.iter().filter(|item| whole(item.kind));
    let mut all: Vec<(f64, u32, [f64; 3])> = finished
        .filter(|item| allowed.contains(&item.id))
        .map(|item| {
            let with = margins([owned.as_slice(), &[holding(judge, item.id)]].concat());
            let gains = paired(with, base, |with, without| with - without);
            let sum: f64 = gains
                .iter()
                .zip(weights)
                .map(|(gain, weight)| gain * weight)
                .sum();
            (sum / book.catalog.price(item.id).max(1.0), item.id, gains)
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    all.into_iter().map(|(_, id, gains)| (id, gains)).collect()
}

/// `advise_with`, and why. For development: it asks everything twice.
pub fn explain_match(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<(Answer, Reasons)> {
    let book = Book::new(sheets, typical);
    let asked = question(&book, known, effort.how(), effort.lineups)?;
    let answer = answer(&book, &asked, &effort.planner);
    let path = explain(&book.catalog, &asked.judge, &asked.request, &effort.planner);
    let stage = asked.judge.stage(asked.request.player.minute + SOON);
    let people = &asked.judge.party.people;
    let names = |ids: &[usize]| -> Vec<String> {
        let there = ids.iter().filter_map(|&at| people.get(at));
        there.map(|person| person.champion.clone()).collect()
    };
    let matchups = |scene: Scene| -> Vec<Matchup> {
        let fights = scene.of(&stage.fights).iter();
        let mut all: Vec<Matchup> = fights
            .map(|fight| Matchup {
                allies: names(&fight.sides.allies),
                enemies: names(&fight.sides.enemies),
                finds: fight.sides.finds,
                share: fight.share,
            })
            .collect();
        all.sort_by(|a, b| b.share.total_cmp(&a.share));
        all
    };
    let gains = asked.cut.stats.iter();
    let mut stats: Vec<(String, f64)> = gains.map(|(s, g)| (format!("{s:?}"), *g)).collect();
    stats.sort_by(|a, b| b.1.total_cmp(&a.1));
    let reasons = Reasons {
        path,
        lane: matchups(Scene::Lane),
        encounter: matchups(Scene::Encounter),
        team: matchups(Scene::Teamfight),
        stats,
        dropped: asked.cut.dropped.clone(),
        first: first(&book, &asked),
        cost: cost(&asked.judge, asked.request.player.minute + SOON),
    };
    Some((answer, reasons))
}

/// What each of these orders is worth in this match, in seconds over buying nothing: the very
/// measure the recommendation is chosen by.
pub fn appraise_match(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
    orders: &[Vec<u32>],
) -> Option<Vec<f64>> {
    let book = Book::new(sheets, typical);
    let asked = question(&book, known, effort.how(), effort.lineups)?;
    let (catalog, planner) = (&book.catalog, &effort.planner);
    Some(appraise(
        catalog,
        &asked.judge,
        &asked.request,
        planner,
        orders,
    ))
}

/// How many of the choices made besides items, the keystone and the ability finished first, the
/// build does not go with, for want of items that go with them. It takes a small part of the time of
/// an answer, so that every keystone people bring can be asked about.
pub fn choices_let_go(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<usize> {
    let book = Book::new(sheets, typical);
    let asked = question(&book, known, effort.how(), effort.lineups)?;
    Some(asked.request.lets_go(&book.catalog))
}
